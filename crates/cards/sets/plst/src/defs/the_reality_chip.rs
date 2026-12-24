use crate::ids::THE_REALITY_CHIP;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Reality Chip: You may look at the top card of your library any time.
// As long as The Reality Chip is attached to a creature, you may play lands and cast spells from the top of your library.
// Reconfigure {2}{U} ({2}{U}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_REALITY_CHIP,
        "The Reality Chip",
        "{1}{U}",
        &["Equipment", "Jellyfish"],
        0,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rules 601.3 / 305.1: playing the top card of the library.
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().attached_to(ObjectFilter::creature()),
        },
        StaticAbility::may_play(
            ObjectFilter::card_in_library()
                .you_control()
                .top_of_library(),
        ),
    ))
    .with_reconfigure("{2}{U}")
}
