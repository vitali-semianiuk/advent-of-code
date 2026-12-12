module AocProgress
  CELL = 18
  GAP = 3
  PITCH = CELL + GAP
  DAYS = 25
  PAD = 14
  LABEL_W = 46
  COUNT_W = 70
  HEADER_H = 44
  AXIS_H = 16

  BG = '#0f0f23'
  BORDER = '#2a2a4a'
  GREEN = '#00cc00'
  TEXT = '#cccccc'
  MUTED = '#5c5c7a'
  FONT = "'Source Code Pro', 'SFMono-Regular', Menlo, Consolas, monospace"

  # Stars per state, as AoC counts them: both parts = 2, one part = 1.
  STARS = { 'solved' => 2, 'half' => 1, 'unsolved' => 0 }.freeze
  STATES = STARS.keys.freeze

  STAR_R = 7.5
  STAR_POINTS = (0...10).map do |k|
    angle = -Math::PI / 2 + k * Math::PI / 5
    radius = k.even? ? STAR_R : STAR_R * 0.381966 # inner/outer = 1/φ²
    [(CELL / 2.0 + radius * Math.cos(angle)).round(2), (CELL / 2.0 + radius * Math.sin(angle)).round(2)]
  end.map { |px, py| "#{px},#{py}" }.join(' ')

  DEFS = <<~SVG.gsub(/^\s+/, '')
    <defs>
      <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stop-color="#16162e"/>
        <stop offset="1" stop-color="#0b0b1c"/>
      </linearGradient>
      <linearGradient id="gold" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stop-color="#fff27a"/>
        <stop offset="1" stop-color="#ffb800"/>
      </linearGradient>
      <linearGradient id="silver" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" stop-color="#e6e6ee"/>
        <stop offset="1" stop-color="#9a9aaa"/>
      </linearGradient>
      <filter id="glow" x="-60%" y="-60%" width="220%" height="220%">
        <feGaussianBlur stdDeviation="1.6" result="b"/>
        <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
      </filter>
      <polygon id="star" points="#{STAR_POINTS}" stroke-width="1.2" stroke-linejoin="round"/>
    </defs>
  SVG

  # state => attributes for the <use> element
  STAR_STYLE = {
    'solved' => 'fill="url(#gold)" stroke="#ffd700" filter="url(#glow)"',
    'half' => 'fill="url(#silver)" stroke="#c0c0c0"',
    'unsolved' => 'fill="#26263a" stroke="#333348"'
  }.freeze

  def self.render_svg(years)
    rows = years.map { |entry| normalize_year(entry) }
                .sort_by { |row| -Integer(row[:year]) }

    max_days = rows.map { |r| r[:states].keys.max || 0 }.max || 0
    grid_w = max_days * PITCH - GAP
    width = PAD * 2 + LABEL_W + grid_w + COUNT_W
    top = PAD + HEADER_H + AXIS_H
    height = top + (rows.empty? ? 0 : rows.size * PITCH - GAP) + PAD

    total = rows.sum { |r| r[:stars] }
    total_max = rows.sum { |r| r[:total_days] * 2 }
    grid_x = PAD + LABEL_W
    right = width - PAD

    parts = [%(<svg xmlns="http://www.w3.org/2000/svg" width="#{width}" height="#{height}" viewBox="0 0 #{width} #{height}">)]
    parts << DEFS
    parts << %(<rect x="0.5" y="0.5" width="#{width - 1}" height="#{height - 1}" rx="12" fill="url(#bg)" stroke="#{BORDER}"/>)

    # header: title + overall total
    parts << %(<text x="#{PAD}" y="#{PAD + 20}" font-family="#{FONT}" font-size="16" font-weight="bold" fill="#{GREEN}">Advent of Code</text>)
    parts << %(<text x="#{right}" y="#{PAD + 20}" text-anchor="end" font-family="#{FONT}" font-size="15" font-weight="bold" fill="#ffd700">★ #{total}<tspan fill="#{MUTED}"> / #{total_max}</tspan></text>)
    parts << %(<line x1="#{PAD}" y1="#{PAD + HEADER_H - 8}" x2="#{right}" y2="#{PAD + HEADER_H - 8}" stroke="#{BORDER}"/>)

    # day axis
    [1, 5, 10, 15, 20, 25].select { |d| d <= max_days }.each do |day|
      cx = grid_x + (day - 1) * PITCH + CELL / 2.0
      parts << %(<text x="#{cx}" y="#{top - 5}" text-anchor="middle" font-family="#{FONT}" font-size="9" fill="#{MUTED}">#{day}</text>)
    end

    rows.each_with_index do |row, i|
      y = top + i * PITCH
      year_max = row[:total_days] * 2
      complete = row[:stars] == year_max

      parts << %(<text x="#{PAD}" y="#{y + 14}" font-family="#{FONT}" font-size="13" fill="#{TEXT}">#{row[:year]}</text>)
      row[:states].each do |day, state|
        x = grid_x + (day - 1) * PITCH
        parts << %(<use href="#star" x="#{x}" y="#{y}" #{STAR_STYLE.fetch(state)}/>)
      end

      slash_x = grid_x + grid_w + 12 + 26 # the "/" column: solved count ends here, max starts here
      color = complete ? '#ffd700' : TEXT
      parts << %(<text x="#{slash_x}" y="#{y + 14}" text-anchor="end" font-family="#{FONT}" font-size="12" fill="#{color}">#{row[:stars]}</text>)
      parts << %(<text x="#{slash_x}" y="#{y + 14}" font-family="#{FONT}" font-size="12" fill="#{MUTED}">/#{year_max}</text>)
    end

    parts << '</svg>'
    parts.join("\n")
  end

  def self.normalize_year(entry)
    year = entry[:year] || entry['year']
    days = entry[:days] || entry['days'] || []
    states = {}
    days.each do |d|
      day = d[:day] || d['day']
      state = d[:state] || d['state']
      unless day.is_a?(Integer) && day.between?(1, DAYS)
        raise ArgumentError, "invalid day #{day.inspect} for year #{year} (expected 1..#{DAYS})"
      end
      unless STARS.key?(state)
        raise ArgumentError, "unknown state #{state.inspect} for year #{year} day #{day}"
      end
      states[day] = state
    end
    # every day present in the array exists; stars are drawn only for those
    { year: year, total_days: states.size, states: states, stars: states.values.sum { |s| STARS.fetch(s) } }
  end
end

if __FILE__ == $PROGRAM_NAME
  require 'json'
  begin
    abort("usage: ruby aoc_progress.rb [input.json]") if ARGV.size > 1
    input = ARGV.empty? ? $stdin.read : File.read(ARGV[0])
    puts AocProgress.render_svg(JSON.parse(input))
  rescue JSON::ParserError, Errno::ENOENT, ArgumentError => e
    warn "error: #{e.message}"
    exit 1
  end
end

=begin
(function() {
  const year = Array.from(document.querySelectorAll("a[class^=calendar-day]")).map(el => el.href.split('/')[3])[0]
  const days = Array.from(document.querySelectorAll("a[class^=calendar-day]")).map(el => {
    const day = +el.classList[0].match(/calendar-day(\d+)/)[1]
    const stateClass = el.classList[1]
    let state = 'unsolved'
    if (stateClass === 'calendar-verycomplete') state = 'solved'
    if (stateClass === 'calendar-complete') state = 'half'
    return ({ day, state })
  })
  return ({ year, days })
})()
=end
