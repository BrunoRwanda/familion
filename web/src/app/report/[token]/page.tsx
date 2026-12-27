import { Suspense } from "react";
import { PublicReportView } from "@/components/report/public-report-view";

export default function PublicReportPage() {
  return (
    <Suspense fallback={<div className="min-h-screen bg-[#120D1E]" />}>
      <PublicReportView />
    </Suspense>
  );
}
