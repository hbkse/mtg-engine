use crate::helpers::*;
use crate::ids::ANTAGONIST_INCORPORATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::Predicate;

// Antagonist Incorporator: Artifact creatures you control have "Whenever this creature deals combat damage to a player, you may pay {1}. If you do, create a 1/1 colorless Borg artifact creature token."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANTAGONIST_INCORPORATOR,
        "Antagonist Incorporator",
        "{1}{W}",
        &["Borg"],
        2,
        3,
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
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("trk", token_ids::BORG),
                        1,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may pay {1}. If you do, create a 1/1 colorless Borg artifact creature token."),
        ),
    }))
}
