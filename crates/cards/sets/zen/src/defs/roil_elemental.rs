use crate::helpers::*;
use crate::ids::ROIL_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Roil Elemental: Flying
// Landfall — Whenever a land you control enters, you may gain control of target creature for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROIL_ELEMENTAL, "Roil Elemental", "{3}{U}{U}{U}", &["Elemental"], 3, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::ForAsLongAs {
                        condition: ForAsLongAs::YouControlSource,
                        effect: Box::new(Effect::GainControl {
                            what: Objects::Target(0),
                            player: PlayerRef::Controller,
                            // `ForAsLongAs` replaces the "until end of turn" duration.
                            until_end_of_turn: true,
                        }),
                    }),
                },
            )
            .with_text("Landfall — Whenever a land you control enters, you may gain control of target creature for as long as you control this creature."),
        )
}
