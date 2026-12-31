// The box 3 field of the forms of accounts, debts and houses (CSD-044 REQ-3). Rust says whether it is
// shown and which items have it ticked; this file only shows the box and reads it.
import { invoke } from './ipc.js';
import { $ } from './dom.js';

/** Whether the field is shown, and the ids that have it ticked. */
export const loadBox3Marks = () => invoke('get_box3_marks');

/**
 * The checkbox `id` in a form. `list` is the field of the marks that holds the ticked ids.
 * `args()` gives what a create or update command takes: nothing while the field is hidden.
 */
export function createBox3Field(id, list = 'excluded') {
  const input = () => $(id).querySelector('input');
  return {
    fill(marks, itemId) {
      $(id).hidden = !marks?.shown;
      input().checked = Boolean(marks?.[list]?.includes(itemId));
    },
    args: () => ($(id).hidden ? {} : { box3: input().checked }),
  };
}
