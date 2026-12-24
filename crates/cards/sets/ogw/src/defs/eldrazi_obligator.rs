use crate::helpers::*;
use crate::ids::ELDRAZI_OBLIGATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Eldrazi Obligator: Devoid (This card has no color.)
// When you cast this spell, you may pay {1}{C}. If you do, gain control of target creature until end of turn, untap that creature, and it gains haste until end of turn. ({C} represents colorless mana.)
// Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDRAZI_OBLIGATOR, "Eldrazi Obligator", "{2}{R}", &["Eldrazi"], 3, 1)
        .devoid()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![TargetSpec::creature()],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{C}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::GainControl {
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            until_end_of_turn: true,
                        },
                        Effect::Untap(Objects::Target(0)),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("When you cast this spell, you may pay {1}{C}. If you do, gain control of target creature until end of turn, untap that creature, and it gains haste until end of turn. ({C} represents colorless mana.)"),
        )
        .with_keywords(&[Keyword::Haste])
}
