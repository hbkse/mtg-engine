use crate::ids::HEART_OF_YAVIMAYA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heart of Yavimaya: If this land would enter, sacrifice a Forest instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard.
// {T}: Add {G}.
// {T}: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(HEART_OF_YAVIMAYA, "Heart of Yavimaya")
        .with_ability(Ability::enters_only_if_you_sacrifice(
            ObjectFilter::permanent().subtype("Forest"),
            1,
        ))
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(Objects::Target(0), 1, 1),
            )
            .with_text("{T}: Target creature gets +1/+1 until end of turn."),
        )
}
