use crate::helpers::*;
use crate::ids::HELM_OF_POSSESSION;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Helm of Possession: You may choose not to untap this artifact during your untap step.
// {2}, {T}, Sacrifice a creature: Gain control of target creature for as long as you control this artifact and this artifact remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HELM_OF_POSSESSION, "Helm of Possession", "{4}")
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        // Rule 611.2b: over once this artifact leaves your control or untaps.
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![TargetSpec::creature()],
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::permanent().you_control().tapped(true),
                    },
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                },
            )
            .with_text("{2}, {T}, Sacrifice a creature: Gain control of target creature for as long as you control this artifact and this artifact remains tapped."),
        )
}
