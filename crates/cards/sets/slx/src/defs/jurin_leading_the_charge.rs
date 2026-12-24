use crate::helpers::*;
use crate::ids::JURIN_LEADING_THE_CHARGE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Jurin, Leading the Charge: Haste
// Jurin must be blocked if able.
// Whenever Jurin attacks, each creature you control attacking a player gets +1/+0 until end of turn for each creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JURIN_LEADING_THE_CHARGE, "Jurin, Leading the Charge", "{4}{R}{R}", &["Human", "Barbarian"], 4, 6)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::must_be_blocked_if_able(),
        }))
        .with_ability(
            // Two players: the player your creatures attack is your
            // opponent. Rule 508.1b: one attacking a planeswalker isn't
            // attacking a player.
            Ability::when_attacks(Effect::Pump {
                what: Objects::Matching(creatures_you_control().attacking_player(ControllerFilter::Opponent)),
                power: count(ObjectFilter::creature().opponent_controls()),
                toughness: Amount::Fixed(0),
            })
            .with_text("Whenever Jurin attacks, each creature you control attacking a player gets +1/+0 until end of turn for each creature that player controls."),
        )
}
