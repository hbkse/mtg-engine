use crate::helpers::*;
use crate::ids::GOBLINSLIDE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Goblinslide: Whenever you cast a noncreature spell, you may pay {1}. If you do, create a 1/1 red Goblin creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLINSLIDE, "Goblinslide", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{1}"), life: 0 },
                then: Some(Box::new(Effect::create_tokens(
                    token("ktk", token_ids::GOBLIN_1_1_RED).with_keywords(&[Keyword::Haste]),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may pay {1}. If you do, create a 1/1 red Goblin creature token with haste."),
    )
}
