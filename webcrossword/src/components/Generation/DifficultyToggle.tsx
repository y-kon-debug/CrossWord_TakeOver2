/** 生成するパズルの難易度を選ぶラジオボタン（自由生成とコースの両方で使う）。 */
export type Difficulty = 'easy' | 'normal' | 'hard'

const OPTIONS: { value: Difficulty; label: string }[] = [
  { value: 'easy', label: 'かんたん' },
  { value: 'normal', label: 'ふつう' },
  { value: 'hard', label: 'むずかしい' },
]

export function DifficultyToggle({
  value,
  onChange,
  disabled,
}: {
  value: Difficulty
  onChange: (value: Difficulty) => void
  disabled?: boolean
}) {
  return (
    <div className="difficulty-selection">
      <h3>難易度</h3>
      <div className="difficulty-toggle">
        {OPTIONS.map((o) => (
          <label key={o.value} className={value === o.value ? 'selected' : ''}>
            <input
              type="radio"
              name="difficulty"
              value={o.value}
              checked={value === o.value}
              onChange={() => onChange(o.value)}
              disabled={disabled}
            />
            {o.label}
          </label>
        ))}
      </div>
    </div>
  )
}
