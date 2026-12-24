use crate::helpers::*;
use crate::ids::THUNDERKIN_AWAKENER;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thunderkin Awakener: Haste
// Whenever this creature attacks, choose target Elemental creature card in your graveyard with toughness less than this creature's toughness. Return that card to the battlefield tapped and attacking. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERKIN_AWAKENER,
        "Thunderkin Awakener",
        "{1}{R}",
        &["Elemental", "Shaman"],
        1,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature)
                    .subtype("Elemental")
                    .max_toughness_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Toughness,
                        }),
                        -1,
                    )),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                }.named("entered"),
                // Rule 508.4: it enters attacking, never "attacked".
                Effect::PutIntoCombatAttacking(Objects::named("entered")),
                // Rule 603.7c.
                at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
            ]),
        )
        .with_text("Whenever this creature attacks, choose target Elemental creature card in your graveyard with toughness less than this creature's toughness. Return that card to the battlefield tapped and attacking. Sacrifice it at the beginning of the next end step."),
    )
}
