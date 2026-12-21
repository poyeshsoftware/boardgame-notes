# frozen_string_literal: true

module GammonScore
  # Return the points still needed by each player in score order.
  def self.away(target, first, second)
    unless [target, first, second].all? { |n| n.is_a?(Integer) && n >= 0 } &&
           target.positive? && [first, second].min < target
      raise ArgumentError, 'expected a positive target and at most one winner'
    end

    [first, second].map { |score| [target - score, 0].max }
  end
end
