use crate::ids::HORRIBLY_AWRY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Horribly Awry: Devoid (This card has no color.)
// Counter target creature spell with mana value 4 or less. If that spell is countered this way, exile it instead of putting it into its owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HORRIBLY_AWRY, "Horribly Awry", "{1}{U}")
        .devoid()
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .max_mana_value(4),
            )],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: Some(ObjectFilter::spell()),
            },
        )
}
