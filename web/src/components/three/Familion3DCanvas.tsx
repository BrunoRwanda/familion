"use client";

import React, { useEffect, useRef } from "react";
import * as THREE from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { createSculptedBagRig } from "./bagGeometry";
import { createMoneySystemRig } from "./moneySystem";
import { getSceneThemeTokens } from "./palette";
import { createRoundWorldRig } from "./roundWorld";
import { createRwfTextureBundle } from "./rwfTextures";
import { evaluateScrollTimeline, type LandingActIndex } from "./scrollTimeline";

export interface StageHudSnapshot {
  actIndex: LandingActIndex;
  bagBalanceRwf: number;
  activeFlowRwf: number;
  progress: number;
}

interface Familion3DCanvasProps {
  scrollProgressRef: React.RefObject<number>;
  onHudChange: (snapshot: StageHudSnapshot) => void;
  onWebglFailed: () => void;
}

export default function Familion3DCanvas({
  scrollProgressRef,
  onHudChange,
  onWebglFailed,
}: Familion3DCanvasProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const hudCallbackRef = useRef(onHudChange);
  hudCallbackRef.current = onHudChange;

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: true,
        alpha: true,
        powerPreference: "high-performance",
      });
    } catch {
      onWebglFailed();
      return;
    }

    const initialIsDark = document.documentElement.classList.contains("dark");
    const initialTokens = getSceneThemeTokens(initialIsDark);
    let isMobile = window.innerWidth < 768;

    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    renderer.setSize(container.clientWidth || window.innerWidth, container.clientHeight || window.innerHeight);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.08;
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    const fog = new THREE.FogExp2(initialTokens.fogColor, 0.042);
    scene.fog = fog;

    // Procedural studio reflections (zero external HDRI files)
    const pmremGenerator = new THREE.PMREMGenerator(renderer);
    const roomEnv = new RoomEnvironment();
    const envTarget = pmremGenerator.fromScene(roomEnv, 0.04);
    scene.environment = envTarget.texture;
    roomEnv.dispose();

    const camera = new THREE.PerspectiveCamera(
      40,
      (container.clientWidth || window.innerWidth) /
        Math.max(1, container.clientHeight || window.innerHeight),
      0.1,
      60,
    );
    camera.position.set(0, 0.55, isMobile ? 8.1 : 6.75);

    // 3-Point Crimson Studio Lighting
    const ambientLight = new THREE.AmbientLight(
      initialTokens.ambientColor,
      initialTokens.ambientIntensity,
    );
    const keyLight = new THREE.DirectionalLight(
      initialTokens.keyLightColor,
      initialTokens.keyLightIntensity,
    );
    keyLight.position.set(4.5, 6.2, 5.5);

    const rimLight = new THREE.PointLight(
      initialTokens.rimLightColor,
      initialTokens.rimLightIntensity,
      22,
      1.6,
    );
    rimLight.position.set(-4.2, 2.8, -3.5);

    const fillLight = new THREE.DirectionalLight(
      initialTokens.fillLightColor,
      initialTokens.fillLightIntensity,
    );
    fillLight.position.set(-3.5, -2.0, 4.0);

    scene.add(ambientLight, keyLight, rimLight, fillLight);

    // Build procedural textures & 3D rigs
    const textures = createRwfTextureBundle();
    const bagRig = createSculptedBagRig(textures);
    const roundWorld = createRoundWorldRig(textures, initialTokens);
    const moneySystem = createMoneySystemRig(textures, isMobile);

    scene.add(roundWorld.group, bagRig.group, moneySystem.group);

    // Theme observer synced with <html class="dark">
    const applyThemeFromDom = () => {
      const darkNow = document.documentElement.classList.contains("dark");
      const tokens = getSceneThemeTokens(darkNow);
      fog.color.setHex(tokens.fogColor);
      ambientLight.color.setHex(tokens.ambientColor);
      ambientLight.intensity = tokens.ambientIntensity;
      keyLight.color.setHex(tokens.keyLightColor);
      keyLight.intensity = tokens.keyLightIntensity;
      rimLight.color.setHex(tokens.rimLightColor);
      rimLight.intensity = tokens.rimLightIntensity;
      fillLight.color.setHex(tokens.fillLightColor);
      fillLight.intensity = tokens.fillLightIntensity;
      roundWorld.applyTheme(tokens);
    };

    const themeObserver = new MutationObserver(applyThemeFromDom);
    themeObserver.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["class"],
    });

    // Pointer parallax (subtle & calm)
    const pointer = { targetX: 0, targetY: 0, x: 0, y: 0 };
    const handlePointerMove = (event: PointerEvent) => {
      pointer.targetX = (event.clientX / Math.max(1, window.innerWidth) - 0.5) * 2;
      pointer.targetY = (event.clientY / Math.max(1, window.innerHeight) - 0.5) * 2;
    };
    window.addEventListener("pointermove", handlePointerMove, { passive: true });

    // Resize observer
    const handleResize = () => {
      const width = container.clientWidth || window.innerWidth;
      const height = Math.max(1, container.clientHeight || window.innerHeight);
      isMobile = width < 768;
      camera.aspect = width / height;
      camera.updateProjectionMatrix();
      renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
      renderer.setSize(width, height);
    };
    const resizeObserver = new ResizeObserver(handleResize);
    resizeObserver.observe(container);

    // WebGL context loss safety
    const handleContextLost = (event: Event) => {
      event.preventDefault();
    };
    renderer.domElement.addEventListener("webglcontextlost", handleContextLost, false);

    // Animation loop with spring-damped scroll progress (zero per-frame React renders!)
    let rafId = 0;
    let disposed = false;
    let smoothedProgress = scrollProgressRef.current ?? 0;
    let lastHudAct: LandingActIndex = 0;
    let lastHudBalance = -1;
    let lastHudFlow = -1;
    let lastHudEmitMs = 0;
    let prevTime = performance.now();
    let elapsed = 0;

    const bagPos = new THREE.Vector3();

    const animate = (now: number) => {
      if (disposed) return;
      rafId = window.requestAnimationFrame(animate);

      if (document.hidden) {
        prevTime = now;
        return;
      }

      const dt = Math.min(0.05, Math.max(0.001, (now - prevTime) / 1000));
      prevTime = now;
      elapsed += dt;

      const targetProgress = scrollProgressRef.current ?? 0;
      const damp = 1 - Math.exp(-7.5 * dt);
      smoothedProgress += (targetProgress - smoothedProgress) * damp;

      pointer.x += (pointer.targetX - pointer.x) * (1 - Math.exp(-4.5 * dt));
      pointer.y += (pointer.targetY - pointer.y) * (1 - Math.exp(-4.5 * dt));

      const frame = evaluateScrollTimeline(smoothedProgress, isMobile);

      // Emit throttled HUD updates only when act or integer RWF balance changes
      if (
        frame.actIndex !== lastHudAct ||
        frame.bagBalanceRwf !== lastHudBalance ||
        frame.activeFlowRwf !== lastHudFlow ||
        now - lastHudEmitMs > 180
      ) {
        lastHudAct = frame.actIndex;
        lastHudBalance = frame.bagBalanceRwf;
        lastHudFlow = frame.activeFlowRwf;
        lastHudEmitMs = now;
        hudCallbackRef.current({
          actIndex: frame.actIndex,
          bagBalanceRwf: frame.bagBalanceRwf,
          activeFlowRwf: frame.activeFlowRwf,
          progress: smoothedProgress,
        });
      }

      // Position & sculpt the hero crimson bag
      const floatBob = Math.sin(elapsed * 1.45) * 0.085;
      bagPos.set(frame.bagX, frame.bagY + floatBob, 0);
      bagRig.group.position.copy(bagPos);
      bagRig.group.scale.setScalar(frame.bagScale);
      bagRig.group.rotation.y = frame.bagRotationY + pointer.x * 0.24;
      bagRig.group.rotation.x = pointer.y * 0.12;
      bagRig.group.rotation.z = -pointer.x * 0.06;

      bagRig.update({
        time: elapsed,
        bulge: frame.bagBulge,
        mouthOpen: frame.bagMouthOpen,
        giantStackReveal: frame.giantStackReveal,
        giantStackScale: frame.giantStackScale,
      });

      // Update orbiting round spheres, torus rings, custody pods & dual-scope shield
      roundWorld.update({
        time: elapsed,
        bagPos,
        custodyOpacity: frame.custodyOrbsOpacity,
        shieldOpacity: frame.shieldOpacity,
        returnVortex: frame.returnVortex,
        isMobile,
      });

      // Update instanced Rwandan Franc banknotes & coins
      moneySystem.update({
        time: elapsed,
        bagPos,
        bagScale: frame.bagScale,
        billOutflow: frame.billOutflow,
        handoverPhase: frame.handoverPhase,
        scopeSplit: frame.scopeSplit,
        returnVortex: frame.returnVortex,
        custodyTargets: roundWorld.custodyTargets,
        personalTarget: roundWorld.personalTarget,
        isMobile,
      });

      // Smooth camera framing with gentle parallax
      camera.position.set(
        frame.cameraX + pointer.x * 0.28,
        frame.cameraY - pointer.y * 0.18,
        frame.cameraZ,
      );
      camera.lookAt(bagPos.x * 0.45, bagPos.y + 0.15, 0);

      renderer.render(scene, camera);
    };

    rafId = window.requestAnimationFrame(animate);

    return () => {
      disposed = true;
      window.cancelAnimationFrame(rafId);
      themeObserver.disconnect();
      resizeObserver.disconnect();
      window.removeEventListener("pointermove", handlePointerMove);
      renderer.domElement.removeEventListener("webglcontextlost", handleContextLost);

      bagRig.dispose();
      roundWorld.dispose();
      moneySystem.dispose();
      textures.dispose();
      envTarget.dispose();
      pmremGenerator.dispose();
      renderer.dispose();

      if (renderer.domElement.parentNode === container) {
        container.removeChild(renderer.domElement);
      }
    };
  }, [onWebglFailed, scrollProgressRef]);

  return (
    <div
      ref={containerRef}
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-0 h-screen w-screen overflow-hidden"
    />
  );
}
