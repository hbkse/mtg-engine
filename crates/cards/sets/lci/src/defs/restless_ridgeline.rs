use crate::helpers::*;
use crate::ids::RESTLESS_RIDGELINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restless Ridgeline: This land enters tapped.
// {T}: Add {R} or {G}.
// {2}{R}{G}: This land becomes a 3/4 red and green Dinosaur creature until end of turn. It's still a land.
// Whenever this land attacks, another target attacking creature gets +2/+0 until end of turn. Untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::land(RESTLESS_RIDGELINE, "Restless Ridgeline")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[ManaType::Red, ManaType::Green]))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{R}{G}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Dinosaur".into()],
                        set_colors: Some(vec![Color::Red, Color::Green]),
                        set_base_pt: Some((3, 4)),
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{2}{R}{G}: This land becomes a 3/4 red and green Dinosaur creature until end of turn. It's still a land."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().attacking().other())],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::Untap(Objects::Target(0)),
                ]),
            )
            .with_text("Whenever this land attacks, another target attacking creature gets +2/+0 until end of turn. Untap that creature."),
        )
}
