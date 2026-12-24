use crate::helpers::*;
use crate::ids::FOOT_CHOPPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Foot Chopper: When this Equipment enters, create a 1/1 black Ninja creature token, then attach this Equipment to it.
// Equipped creature has flying.
// Whenever equipped creature deals combat damage to a player, you may sacrifice it. If you do, draw cards equal to its power.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FOOT_CHOPPER, "Foot Chopper", "{1}{B}", "{2}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::create_tokens(token("tmt", token_ids::NINJA_1_1_BLACK), 1).named("created"),
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::named("created"),
                },
            ]))
            .with_text("When this Equipment enters, create a 1/1 black Ninja creature token, then attach this Equipment to it."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    // "It" is the creature that dealt the damage (608.2k).
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                    },
                    then: Some(Box::new(Effect::DrawCards {
                        player: PlayerRef::Controller,
                        // Its power as it last existed (608.2h).
                        count: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Power,
                        },
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever equipped creature deals combat damage to a player, you may sacrifice it. If you do, draw cards equal to its power."),
        )
}
