use crate::helpers::*;
use crate::ids::SMOLDERING_STAGECOACH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Smoldering Stagecoach: Smoldering Stagecoach's power is equal to the number of instant and sorcery cards in your graveyard.
// Whenever this Vehicle attacks, the next instant spell and the next sorcery spell you cast this turn each have cascade. (When you cast the next instant spell and the next sorcery spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
// Crew 2
pub fn card() -> CardDefinition {
    // Rule 611.2f: one effect for each, used up separately.
    let next_has_cascade = |kind| Effect::NextSpellThisTurn {
        spells: ObjectFilter::spell().with_type(kind),
        ability: Box::new(Ability::cascade()),
    };
    CardDefinition::artifact(SMOLDERING_STAGECOACH, "Smoldering Stagecoach", "{3}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(0, 5)
        .star_pt(true, false)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(instant_or_sorcery_in_your_graveyard()),
                toughness: Amount::Fixed(5),
            },
        ))
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                next_has_cascade(CardType::Instant),
                next_has_cascade(CardType::Sorcery),
            ]))
            .with_text("Whenever this Vehicle attacks, the next instant spell and the next sorcery spell you cast this turn each have cascade."),
        )
        .with_ability(Ability::crew(2))
}
