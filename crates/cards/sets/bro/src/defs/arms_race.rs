use crate::helpers::*;
use crate::ids::ARMS_RACE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Arms Race: {3}{R}: You may put an artifact card from your hand onto the battlefield. That artifact gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARMS_RACE, "Arms Race", "{3}{R}").with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                // "That artifact": only if one was put onto the battlefield.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        gains_keyword_indefinitely(Objects::named("taken"), Haste),
                        at_next_end_step(Effect::sacrifice(Objects::named("taken"))),
                    ]),
                ),
            ]),
        )
        .with_text("{3}{R}: You may put an artifact card from your hand onto the battlefield. That artifact gains haste. Sacrifice it at the beginning of the next end step."),
    )
}
