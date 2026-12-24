use crate::helpers::*;
use crate::ids::MANA_CHARGED_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mana-Charged Dragon: Flying, trample
// Join forces — Whenever this creature attacks or blocks, each player starting with you may pay any amount of mana. This creature gets +X/+0 until end of turn, where X is the total amount of mana paid this way.
pub fn card() -> CardDefinition {
    let pump = Effect::seq(vec![
        join_forces(),
        Effect::Pump {
            what: Objects::This,
            power: Amount::named(JOIN_FORCES),
            toughness: Amount::Fixed(0),
        },
    ]);
    CardDefinition::creature(MANA_CHARGED_DRAGON, "Mana-Charged Dragon", "{4}{R}{R}", &["Dragon"], 5, 5)
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(
            Ability::triggered(Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]), vec![], pump)
                .with_text("Join forces — Whenever this creature attacks or blocks, each player starting with you may pay any amount of mana. This creature gets +X/+0 until end of turn, where X is the total amount of mana paid this way."),
        )
}
