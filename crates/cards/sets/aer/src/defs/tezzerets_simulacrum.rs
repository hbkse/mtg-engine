use crate::helpers::*;
use crate::ids::TEZZERETS_SIMULACRUM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tezzeret's Simulacrum: {T}: Target opponent loses 1 life. If you control a Tezzeret planeswalker, that player loses 3 life instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEZZERETS_SIMULACRUM, "Tezzeret's Simulacrum", "{3}", &["Golem"], 2, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::opponent()],
                Effect::if_else(
                    control_at_least(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .subtype("Tezzeret"),
                        1,
                    ),
                    lose(3, PlayerRef::Target(0)),
                    lose(1, PlayerRef::Target(0)),
                ),
            )
            .with_text("{T}: Target opponent loses 1 life. If you control a Tezzeret planeswalker, that player loses 3 life instead."),
        )
}
