require_relative 'lib/gammon_score'
raise unless GammonScore.away(7, 5, 3) == [2, 4]
raise unless GammonScore.away(3, 0, 4) == [3, 0]
[[0,0,0], [1,1,1], [3,-1,0], [2,1.5,0]].each do |scores|
  begin
    GammonScore.away(*scores)
    raise 'expected argument error'
  rescue ArgumentError
  end
end
