/**
 * What a study made from a template starts with, handed from the "New study" flow to the
 * study page for this browser session: the agent goal to pre-fill (never started) and the
 * param values the template's input fills (a ticker). The template itself is stored on the
 * study (`template_id`); this only carries the user's answers to it.
 */
const KEY = (id) => `lab.start.${id}`;

export function setStudyStart(studyId, start) {
  try {
    sessionStorage.setItem(KEY(studyId), JSON.stringify(start ?? {}));
  } catch {
    /* storage refused: the study page falls back to the study's own question */
  }
}

export function studyStart(studyId) {
  try {
    const v = JSON.parse(sessionStorage.getItem(KEY(studyId)) ?? 'null');
    return v && typeof v === 'object' ? v : null;
  } catch {
    return null;
  }
}

/** The goal is offered once: a run started from it (or cleared) does not bring it back. */
export function dropStartGoal(studyId) {
  const v = studyStart(studyId);
  if (!v?.goal) return;
  setStudyStart(studyId, { ...v, goal: '' });
}
