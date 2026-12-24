use crate::ids::WANDERWINE_PROPHETS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wanderwine Prophets: Champion a Merfolk (When this enters, sacrifice it unless you exile another Merfolk you control. When this leaves the battlefield, that card returns to the battlefield.)
// Whenever this creature deals combat damage to a player, you may sacrifice a Merfolk. If you do, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERWINE_PROPHETS,
        "Wanderwine Prophets",
        "{4}{U}{U}",
        &["Merfolk", "Wizard"],
        4,
        4,
    )
    .champion(ObjectFilter::permanent().subtype("Merfolk"), "a Merfolk")
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().subtype("Merfolk").you_control(),
                },
                then: Some(Box::new(Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice a Merfolk. If you do, take an extra turn after this one."),
    )
}
