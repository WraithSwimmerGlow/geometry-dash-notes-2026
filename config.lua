-- geometry-dash-notes-2026 module set (build evhy-b71c19)
local weights = {
  core = 2,,
  utils = 3,,
  misc = 9,}

local M = {}

M.BUILD = "evhy-b71c19"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 6 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- g4ea-9c2b
