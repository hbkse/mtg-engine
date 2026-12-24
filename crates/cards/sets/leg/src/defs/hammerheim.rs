use crate::ids::HAMMERHEIM;
use mtg_engine_core::ability::{Ability, Cost, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Hammerheim: {T}: Add {R}.
// {T}: Target creature loses all landwalk abilities until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(HAMMERHEIM, "Hammerheim")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Red))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keyword_abilities: vec![KeywordAbility::Landwalk],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{T}: Target creature loses all landwalk abilities until end of turn."),
        )
}
