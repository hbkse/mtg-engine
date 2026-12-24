use crate::helpers::*;
use crate::ids::HARDENED_ACADEMIC;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Hardened Academic: Flying, haste
// Discard a card: This creature gains lifelink until end of turn.
// Whenever one or more cards leave your graveyard, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARDENED_ACADEMIC, "Hardened Academic", "{R}{W}", &["Bird", "Cleric"], 2, 1)
        .with_keywords(&[Flying, Haste])
        .with_ability(
            Ability::activated(vec![Cost::DiscardCard], vec![], Effect::gain_keyword(Objects::This, Lifelink))
                .with_text("Discard a card: This creature gains lifelink until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![TargetSpec::creature().you_control()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever one or more cards leave your graveyard, put a +1/+1 counter on target creature you control."),
        )
}
