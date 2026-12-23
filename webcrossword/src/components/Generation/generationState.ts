/** 生成が終わってパズル画面へ移る直前か。 */
export const isGenerationDone = (s: {
  isGenerating: boolean
  generationProgress: number
  generationError: string | null
}) => !s.isGenerating && s.generationProgress === 100 && !s.generationError
