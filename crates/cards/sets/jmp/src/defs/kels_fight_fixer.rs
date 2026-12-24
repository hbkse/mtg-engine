use crate::helpers::*;
use crate::ids::KELS_FIGHT_FIXER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Kels, Fight Fixer: Menace
// Whenever you sacrifice a creature, you may pay {U/B}. If you do, draw a card. ({U/B} can be paid with either {U} or {B}.)
// {1}, Sacrifice a creature: Kels gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KELS_FIGHT_FIXER, "Kels, Fight Fixer", "{2}{B}{B}", &["Azra", "Warlock"], 4, 3)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::sacrificed(creatures_you_control()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{U/B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever you sacrifice a creature, you may pay {U/B}. If you do, draw a card. ({U/B} can be paid with either {U} or {B}.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeMatching(ObjectFilter::creature())],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            )
            .with_text("{1}, Sacrifice a creature: Kels gains indestructible until end of turn."),
        )
}
