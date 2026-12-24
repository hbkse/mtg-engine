use crate::helpers::*;
use crate::ids::SPIRIT_BONDS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Indestructible, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spirit Bonds: Whenever a nontoken creature you control enters, you may pay {W}. If you do, create a 1/1 white Spirit creature token with flying.
// {1}{W}, Sacrifice a Spirit: Target non-Spirit creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIRIT_BONDS, "Spirit Bonds", "{1}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().token(false)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{W}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("m15", token_ids::SPIRIT_1_1_WHITE_FLYING),
                        1,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a nontoken creature you control enters, you may pay {W}. If you do, create a 1/1 white Spirit creature token with flying."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{W}"),
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Spirit")),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::creature().not_subtype("Spirit"),
                )],
                Effect::gain_keyword(Objects::Target(0), Indestructible),
            )
            .with_text("{1}{W}, Sacrifice a Spirit: Target non-Spirit creature gains indestructible until end of turn."),
        )
}
