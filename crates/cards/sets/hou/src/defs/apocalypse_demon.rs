use crate::helpers::*;
use crate::ids::APOCALYPSE_DEMON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Apocalypse Demon: Flying
// Apocalypse Demon's power and toughness are each equal to the number of cards in your graveyard.
// At the beginning of your upkeep, tap this creature unless you sacrifice another creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(APOCALYPSE_DEMON, "Apocalypse Demon", "{4}{B}{B}", &["Demon"], 0, 0)
        .star_pt(true, true)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::card_in_graveyard().you_own()),
            toughness: count(ObjectFilter::card_in_graveyard().you_own()),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: creatures_you_control().other(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::Tap(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, tap this creature unless you sacrifice another creature."),
        )
}
