use crate::helpers::*;
use crate::ids::INVENTORS_FAIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Inventors' Fair: At the beginning of your upkeep, if you control three or more artifacts, you gain 1 life.
// {T}: Add {C}.
// {4}, {T}, Sacrifice Inventors' Fair: Search your library for an artifact card, reveal it, put it into your hand, then shuffle. Activate only if you control three or more artifacts.
pub fn card() -> CardDefinition {
    let artifacts = || control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 3);
    CardDefinition::land(INVENTORS_FAIR, "Inventors' Fair")
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                artifacts(),
                vec![],
                Effect::gain_life(1),
            )
            .with_text("At the beginning of your upkeep, if you control three or more artifacts, you gain 1 life."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(artifacts()),
                ..ActivatedAbility::new(
                    vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis],
                    vec![],
                    Effect::search_library(
                        ObjectFilter::card_in_library().with_type(CardType::Artifact),
                        1,
                        CardDestination::Hand,
                    ),
                )
            })
            .with_text("{4}, {T}, Sacrifice Inventors' Fair: Search your library for an artifact card, reveal it, put it into your hand, then shuffle. Activate only if you control three or more artifacts."),
        )
}
