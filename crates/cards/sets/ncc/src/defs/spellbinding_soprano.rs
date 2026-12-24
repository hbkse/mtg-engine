use crate::ids::SPELLBINDING_SOPRANO;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Spellbinding Soprano: Whenever this creature attacks, instant and sorcery spells you cast this turn cost {1} less to cast.
// Encore {3}{R} ({3}{R}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLBINDING_SOPRANO,
        "Spellbinding Soprano",
        "{1}{R}",
        &["Human", "Bard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(
            // Rules 118.7a / 611.2c: spells cast later this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CostReduction {
                spells: ObjectFilter::spell()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                amount: 1,
                per: None,
            })]),
        )
        .with_text("Whenever this creature attacks, instant and sorcery spells you cast this turn cost {1} less to cast."),
    )
    .with_ability(Ability::encore("{3}{R}"))
}
