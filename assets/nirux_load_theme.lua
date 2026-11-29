-- NIRUX - Load NIRUX theme
-- Loads the NIRUX theme made by nirux-reapertheme without restarting
-- REAPER: ColorThemes/NIRUX.ReaperThemeZip (the one that follows the NIRUX
-- theme), else the newest NIRUX theme in ColorThemes.
-- Installed by nirux-reapertheme. MIT licence.

local dir = reaper.GetResourcePath() .. "/ColorThemes/"
local path = dir .. "NIRUX.ReaperThemeZip"

local function exists(p)
  local f = io.open(p, "rb")
  if f then f:close() return true end
  return false
end

if not exists(path) then
  path = nil
  local i = 0
  while true do
    local name = reaper.EnumerateFiles(dir, i)
    if not name then break end
    if name:match("^NIRUX.*%.ReaperThemeZip$") then
      path = dir .. name
    end
    i = i + 1
  end
end

if path then
  reaper.OpenColorThemeFile(path)
else
  reaper.ShowMessageBox(
    "No NIRUX theme in " .. dir .. "\n\nRun: nirux-reapertheme install",
    "NIRUX theme", 0)
end
