use crate::helpers::*;
use crate::ids::LEGIONS_INITIATIVE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Legion's Initiative: Red creatures you control get +1/+0.
// White creatures you control get +0/+1.
// {R}{W}, Exile this enchantment: Exile all creatures you control. At the beginning of the next combat, return those cards to the battlefield under their owner's control and those creatures gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEGIONS_INITIATIVE, "Legion's Initiative", "{R}{W}").with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().color(Color::Red),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().color(Color::White),
        power: Amount::Fixed(0),
        toughness: Amount::Fixed(1),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{R}{W}"), Cost::ExileThis],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(creatures_you_control())).named("exiled"),
                // Rule 603.7c: the cards exiled are fixed as the delayed
                // trigger is created.
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins(
                        Step::BeginningOfCombat,
                        Who::Any,
                    ))),
                    Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }.named("entered"),
                        Effect::gain_keyword(Objects::named("entered"), Keyword::Haste),
                    ]),
                ),
            ]),
        )
        .with_text("{R}{W}, Exile this enchantment: Exile all creatures you control. At the beginning of the next combat, return those cards to the battlefield under their owner's control and those creatures gain haste until end of turn."),
    )
}
