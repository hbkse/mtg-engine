use crate::ids::UNSTABLE_FRONTIER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Unstable Frontier: {T}: Add {C}.
// {T}: Target land you control becomes the basic land type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNSTABLE_FRONTIER, "Unstable Frontier")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )],
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_type: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("{T}: Target land you control becomes the basic land type of your choice until end of turn."),
        )
}
