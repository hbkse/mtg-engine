use crate::helpers::*;
use crate::ids::HIVE_MIND_COPROCESSOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::Predicate;

// Hive Mind Coprocessor: Artifact creatures you control have "Whenever this creature deals combat damage to a player, you may pay 1 life. If you do, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIVE_MIND_COPROCESSOR,
        "Hive Mind Coprocessor",
        "{4}{B}",
        &["Borg"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(1),
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may pay 1 life. If you do, draw a card."),
        ),
    }))
}
