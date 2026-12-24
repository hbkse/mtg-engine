use crate::ids::VENGEVINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vengevine: Haste
// Whenever you cast a spell, if it's the second creature spell you cast this turn, you may return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENGEVINE, "Vengevine", "{2}{G}{G}", &["Elemental"], 4, 3)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            // Rule 113.6k: it works from the graveyard; the second creature
            // spell this turn counts those cast while it was elsewhere.
            Ability::triggered_from_graveyard(
                Trigger::casts_nth(Who::You, ObjectFilter::spell().with_type(CardType::Creature), 2),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::put_onto_battlefield(Objects::This)),
                },
            )
            .with_text("Whenever you cast a spell, if it's the second creature spell you cast this turn, you may return this card from your graveyard to the battlefield."),
        )
}
