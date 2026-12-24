use crate::helpers::*;
use crate::ids::DOCTOR_JANE_FOSTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Doctor Jane Foster: Vigilance (Attacking doesn't cause this creature to tap.)
// When Doctor Jane Foster enters, return target creature card with mana value 3 or less from your graveyard to your hand. If you gained life this turn, return that card to the battlefield instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCTOR_JANE_FOSTER,
        "Doctor Jane Foster",
        "{3}{W}",
        &["Human", "Doctor"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::if_else(
                gained_life_this_turn(),
                Effect::put_onto_battlefield(Objects::Target(0)),
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
        .with_text("When Doctor Jane Foster enters, return target creature card with mana value 3 or less from your graveyard to your hand. If you gained life this turn, return that card to the battlefield instead."),
    )
}
