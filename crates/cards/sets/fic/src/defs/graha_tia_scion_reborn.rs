use crate::helpers::*;
use crate::ids::GRAHA_TIA_SCION_REBORN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// G'raha Tia, Scion Reborn: Lifelink
// Throw Wide the Gates — Whenever you cast a noncreature spell, you may pay X life, where X is that spell's mana value. If you do, create a 1/1 colorless Hero creature token and put X +1/+1 counters on it. Do this only once each turn.
pub fn card() -> CardDefinition {
    // Rule 202.3: that spell's mana value, X on the stack included.
    let x = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::ManaValue,
    };
    CardDefinition::creature(GRAHA_TIA_SCION_REBORN, "G'raha Tia, Scion Reborn", "{W}{U}{B}", &["Cat", "Wizard"], 2, 3)
        .legendary()
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life { amount: x() },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::DoneOnceThisTurn,
                        Effect::create_tokens(token("fic", token_ids::HERO_1_1_COLORLESS), 1)
                            .named("created"),
                        Effect::PutCounters {
                            on: Objects::named("created"),
                            counter: CounterKind::PlusOnePlusOne,
                            count: x(),
                        },
                    ]))),
                    otherwise: None,
                },
            )
            .do_only_once_each_turn()
            .with_text("Throw Wide the Gates — Whenever you cast a noncreature spell, you may pay X life, where X is that spell's mana value. If you do, create a 1/1 colorless Hero creature token and put X +1/+1 counters on it. Do this only once each turn."),
        )
}
