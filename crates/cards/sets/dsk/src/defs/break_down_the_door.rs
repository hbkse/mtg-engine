use crate::ids::BREAK_DOWN_THE_DOOR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Break Down the Door: Choose one —
// • Exile target artifact.
// • Exile target enchantment.
// • Manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREAK_DOWN_THE_DOOR, "Break Down the Door", "{2}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::exile(Objects::Target(0)),
        ),
        (vec![], Effect::manifest_dread()),
    ])
}
