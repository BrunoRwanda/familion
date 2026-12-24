"use client";

import React, { useEffect, useRef } from "react";
import * as THREE from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { createSculptedBagRig } from "./bagGeometry";
import {
  createCurrencyInspectorRig,
  type ShowcaseSelection,
} from "./currencyInspector";
import { createRwfMoneyMaterials } from "./moneyMaterials";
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
  showcaseSelection: ShowcaseSelection;
  flipCount: number;
  onHudChange: (snapshot: StageHudSnapshot) => void;
  onWebglFailed: () => void;
}

export default function Familion3DCanvas({
  scrollProgressRef,
  showcaseSelection,
  flipCount,
  onHudChange,
  onWebglFailed,
}: Familion3DCanvasProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const hudCallbackRef = useRef(onHudChange);
  hudCallbackRef.current = onHudChange;

  const selectionRef = useRef<ShowcaseSelection>(showcaseSelection);
  selectionRef.current = showcaseSelection;

  const flipTargetRef = useRef<number>(flipCount * Math.PI);
  flipTargetRef.current = flipCount * Math.PI;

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
    renderer.setSize(
      container.clientWidth || window.innerWidth,
      container.clientHeight || window.innerHeight,
    );
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.08;
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    const fog = new THREE.FogExp2(initialTokens.fogColor, 0.038);
    scene.fog = fog;

    // Procedural studio reflections for realistic metallic coin & paper intaglio highlights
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

    // 3-Point Warm Studio + Crimson Rim Lighting
    const ambientLight = new THREE.AmbientLight(
      initialTokens.ambientColor,
      initialTokens.ambientIntensity,
    );
    const keyLight = new THREE.DirectionalLight(
      initialTokens.keyLightColor,
      initialTokens.keyLightIntensity,
    );
    keyLight.position.set(4.5, 6.2, 5.8);

    const rimLight = new THREE.PointLight(
      initialTokens.rimLightColor,
      initialTokens.rimLightIntensity,
      24,
      1.6,
    );
    rimLight.position.set(-4.2, 2.8, -3.5);

    const fillLight = new THREE.DirectionalLight(
      initialTokens.fillLightColor,
      initialTokens.fillLightIntensity,
    );
    fillLight.position.set(-3.8, 1.5, 4.4);

    scene.add(ambientLight, keyLight, rimLight, fillLight);

    // Build real RWF + burlap PBR textures, shared materials & 3D rigs
    const maxAniso = renderer.capabilities.getMaxAnisotropy();
    const textures = createRwfTextureBundle(maxAniso);
    const moneyMats = createRwfMoneyMaterials(textures);
    const bagRig = createSculptedBagRig(textures, moneyMats);
    const roundWorld = createRoundWorldRig(textures, initialTokens);
    const moneySystem = createMoneySystemRig(moneyMats, isMobile);
    const inspectorRig = createCurrencyInspectorRig(moneyMats);

    scene.add(roundWorld.group, bagRig.group, moneySystem.group, inspectorRig.group);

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

    // Pointer parallax + interactive 360-degree drag-to-spin inspection
    const pointer = { targetX: 0, targetY: 0, x: 0, y: 0 };
    const drag = {
      active: false,
      lastX: 0,
      lastY: 0,
      targetYaw: 0,
      targetPitch: 0,
      yaw: 0,
      pitch: 0,
    };

    const handlePointerDown = (event: PointerEvent) => {
      const target = event.target as HTMLElement | null;
      if (target?.closest("a, button, input, select, textarea, nav")) return;
      drag.active = true;
      drag.lastX = event.clientX;
      drag.lastY = event.clientY;
    };

    const handlePointerMove = (event: PointerEvent) => {
      pointer.targetX = (event.clientX / Math.max(1, window.innerWidth) - 0.5) * 2;
      pointer.targetY = (event.clientY / Math.max(1, window.innerHeight) - 0.5) * 2;

      if (drag.active) {
        const dx = event.clientX - drag.lastX;
        const dy = event.clientY - drag.lastY;
        drag.lastX = event.clientX;
        drag.lastY = event.clientY;
        drag.targetYaw += dx * 0.0095;
        drag.targetPitch = THREE.MathUtils.clamp(
          drag.targetPitch + dy * 0.0065,
          -0.85,
          0.85,
        );
      }
    };

    const handlePointerUp = () => {
      drag.active = false;
    };

    window.addEventListener("pointerdown", handlePointerDown, { passive: true });
    window.addEventListener("pointermove", handlePointerMove, { passive: true });
    window.addEventListener("pointerup", handlePointerUp, { passive: true });
    window.addEventListener("pointercancel", handlePointerUp, { passive: true });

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

    const handleContextLost = (event: Event) => {
      event.preventDefault();
    };
    renderer.domElement.addEventListener("webglcontextlost", handleContextLost, false);

    // Animation loop (zero per-frame React state updates)
    let rafId = 0;
    let disposed = false;
    let smoothedProgress = scrollProgressRef.current ?? 0;
    let smoothedFlip = flipTargetRef.current;
    let bagDim = 1;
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

      const rotDamp = 1 - Math.exp(-8.0 * dt);
      smoothedFlip += (flipTargetRef.current - smoothedFlip) * rotDamp;
      drag.yaw += (drag.targetYaw - drag.yaw) * rotDamp;
      drag.pitch += (drag.targetPitch - drag.pitch) * rotDamp;

      pointer.x += (pointer.targetX - pointer.x) * (1 - Math.exp(-4.5 * dt));
      pointer.y += (pointer.targetY - pointer.y) * (1 - Math.exp(-4.5 * dt));

      const selection = selectionRef.current;
      const inspecting = selection !== "bag";
      bagDim += ((inspecting ? 0.34 : 1.0) - bagDim) * rotDamp;

      const frame = evaluateScrollTimeline(smoothedProgress, isMobile);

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

      // Position & sculpt the 3D woven burlap money bag
      const floatBob = Math.sin(elapsed * 1.45) * 0.065;
      const pushBackZ = (1 - bagDim) * -4.2;
      bagPos.set(frame.bagX, frame.bagY + floatBob, pushBackZ);
      bagRig.group.position.copy(bagPos);
      bagRig.group.scale.setScalar(frame.bagScale * (0.72 + bagDim * 0.28));
      bagRig.group.rotation.y =
        frame.bagRotationY +
        (inspecting ? elapsed * 0.14 : drag.yaw + smoothedFlip) +
        pointer.x * 0.22;
      bagRig.group.rotation.x =
        (inspecting ? 0.06 : drag.pitch * 0.45) + pointer.y * 0.1;
      bagRig.group.rotation.z = -pointer.x * 0.04;

      bagRig.update({
        time: elapsed,
        bulge: frame.bagBulge,
        mouthOpen: frame.bagMouthOpen,
        giantStackReveal: frame.giantStackReveal,
        giantStackScale: frame.giantStackScale,
      });

      // Update orbiting round spheres, rings, custody pods & personal shield
      roundWorld.update({
        time: elapsed,
        bagPos,
        custodyOpacity: frame.custodyOrbsOpacity * bagDim,
        shieldOpacity: frame.shieldOpacity * bagDim,
        returnVortex: frame.returnVortex,
        isMobile,
      });

      // Update instanced double-sided RWF banknotes & 100 RWF coins
      moneySystem.update({
        time: elapsed,
        bagPos,
        bagScale: frame.bagScale * (0.72 + bagDim * 0.28),
        billOutflow: frame.billOutflow,
        handoverPhase: frame.handoverPhase,
        scopeSplit: frame.scopeSplit,
        returnVortex: frame.returnVortex,
        custodyTargets: roundWorld.custodyTargets,
        personalTarget: roundWorld.personalTarget,
        isMobile,
      });

      // Update hero close-up 3D Currency Inspector (front & back inspection)
      inspectorRig.update({
        time: elapsed,
        selection,
        dragYaw: drag.yaw,
        dragPitch: drag.pitch,
        flipAngle: smoothedFlip,
        isMobile,
      });

      // Smooth camera framing
      camera.position.set(
        frame.cameraX + pointer.x * 0.26,
        frame.cameraY - pointer.y * 0.16,
        frame.cameraZ,
      );
      camera.lookAt(
        inspecting ? (isMobile ? 0 : 0.48) : bagPos.x * 0.45,
        inspecting ? 0.02 : bagPos.y + 0.12,
        inspecting ? 0.85 : 0,
      );

      renderer.render(scene, camera);
    };

    rafId = window.requestAnimationFrame(animate);

    return () => {
      disposed = true;
      window.cancelAnimationFrame(rafId);
      themeObserver.disconnect();
      resizeObserver.disconnect();
      window.removeEventListener("pointerdown", handlePointerDown);
      window.removeEventListener("pointermove", handlePointerMove);
      window.removeEventListener("pointerup", handlePointerUp);
      window.removeEventListener("pointercancel", handlePointerUp);
      renderer.domElement.removeEventListener("webglcontextlost", handleContextLost);

      bagRig.dispose();
      roundWorld.dispose();
      moneySystem.dispose();
      inspectorRig.dispose();
      moneyMats.dispose();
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
