use crate::helpers::*;
use crate::ids::ANGELFIRE_IGNITION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Angelfire Ignition: Put two +1/+1 counters on target creature. It gains vigilance, trample, lifelink, indestructible, and haste until end of turn.
// Flashback {2}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANGELFIRE_IGNITION, "Angelfire Ignition", "{1}{R}{W}")
        .with_ability(Ability::flashback("{2}{R}{W}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
}
