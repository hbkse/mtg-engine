use crate::ids::WILLOW_SATYR;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Willow Satyr: You may choose not to untap this creature during your untap step.
// {T}: Gain control of target legendary creature for as long as you control this creature and this creature remains tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILLOW_SATYR, "Willow Satyr", "{2}{G}{G}", &["Satyr"], 1, 1)
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().supertype(Supertype::Legendary),
                )],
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
            .with_text("{T}: Gain control of target legendary creature for as long as you control this creature and this creature remains tapped."),
        )
}
