use crate::helpers::*;
use crate::ids::CAPAROCTI_SUNBORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Caparocti Sunborn: Whenever Caparocti Sunborn attacks, you may tap two untapped artifacts and/or creatures you control. If you do, discover 3. (Exile cards from the top of your library until you exile a nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPAROCTI_SUNBORN,
        "Caparocti Sunborn",
        "{2}{R}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    // Rule 118.12: tapping them is a cost paid as it resolves.
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::if_you_tap(
                artifact_or_creature(),
                2,
                Effect::discover(PlayerRef::Controller, Amount::Fixed(3)),
            ),
        )
        .with_text("Whenever Caparocti Sunborn attacks, you may tap two untapped artifacts and/or creatures you control. If you do, discover 3."),
    )
}
