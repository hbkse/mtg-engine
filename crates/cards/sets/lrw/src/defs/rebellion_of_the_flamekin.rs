use crate::helpers::*;
use crate::ids::REBELLION_OF_THE_FLAMEKIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Rebellion of the Flamekin: Whenever you clash, you may pay {1}. If you do, create a 3/1 red Elemental Shaman creature token. If you won, that token gains haste until end of turn. (This ability triggers after the clash ends.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REBELLION_OF_THE_FLAMEKIN, "Rebellion of the Flamekin", "{3}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elemental"])
        .with_ability(
            Ability::triggered(
                Trigger::clashes(Who::You, false),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::create_tokens(
                            token("lrw", crate::token_ids::ELEMENTAL_SHAMAN),
                            1,
                        ).named("created"),
                        Effect::when(
                            Condition::won_triggering_clash(),
                            Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
                        ),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you clash, you may pay {1}. If you do, create a 3/1 red Elemental Shaman creature token. If you won, that token gains haste until end of turn."),
        )
}
