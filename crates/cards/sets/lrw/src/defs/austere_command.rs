use crate::ids::AUSTERE_COMMAND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Austere Command: Choose two —
// • Destroy all artifacts.
// • Destroy all enchantments.
// • Destroy all creatures with mana value 3 or less.
// • Destroy all creatures with mana value 4 or greater.
pub fn card() -> CardDefinition {
    let destroy = |filter: ObjectFilter| Effect::Destroy(Objects::Matching(filter));
    CardDefinition::sorcery(AUSTERE_COMMAND, "Austere Command", "{4}{W}{W}").modal_choose(
        2,
        false,
        vec![
            (
                vec![],
                destroy(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ),
            (
                vec![],
                destroy(ObjectFilter::permanent().with_type(CardType::Enchantment)),
            ),
            (vec![], destroy(ObjectFilter::creature().max_mana_value(3))),
            (vec![], destroy(ObjectFilter::creature().min_mana_value(4))),
        ],
    )
}
