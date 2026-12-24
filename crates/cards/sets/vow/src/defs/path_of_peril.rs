use crate::ids::PATH_OF_PERIL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Path of Peril: Cleave {4}{W}{B} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Destroy all creatures [with mana value 2 or less].
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PATH_OF_PERIL, "Path of Peril", "{1}{B}{B}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().max_mana_value(2),
            )),
        )
        .with_cleave(
            "{4}{W}{B}",
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
        )
}
