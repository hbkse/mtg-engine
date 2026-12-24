use crate::ids::SCARBLADE_ELITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scarblade Elite: {T}, Exile an Assassin card from your graveyard: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARBLADE_ELITE,
        "Scarblade Elite",
        "{B}{B}",
        &["Elf", "Assassin"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::exile_cards(
                    ObjectFilter::card_in_graveyard()
                        .subtype("Assassin")
                        .you_own(),
                    1,
                ),
            ],
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Exile an Assassin card from your graveyard: Destroy target creature."),
    )
}
