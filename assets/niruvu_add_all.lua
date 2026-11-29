-- NIRUX - Add NIRUVU to all tracks
-- Puts the NIRUVU needle VU meter last in the FX chain of every track that
-- does not have it yet and shows it in the mixer strips. Installed by
-- nirux-reapertheme. MIT licence.

{COMMON}

if not niruvu_installed() then return end
reaper.Undo_BeginBlock()
reaper.PreventUIRefresh(1)
for i = 0, reaper.CountTracks(0) - 1 do
  local tr = reaper.GetTrack(0, i)
  if niruvu_find(tr) < 0 then niruvu_add(tr) end
end
reaper.PreventUIRefresh(-1)
reaper.TrackList_AdjustWindows(false)
reaper.Undo_EndBlock("NIRUVU: add to all tracks", -1)
