use crate::helpers::*;
use crate::ids::GANDALF_GOBLINS_BANE_FLAMESHAPE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Gandalf, Goblins' Bane: Whenever you cast a noncreature spell, Gandalf gets +1/+1 until end of turn and deals 1 damage to each opponent.
// // Flameshape: Look at the top two cards of your library and exile them face down. For as long as they remain exiled, you may play them if you control a Wizard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GANDALF_GOBLINS_BANE_FLAMESHAPE,
        "Gandalf, Goblins' Bane",
        "{2}{R}",
        &["Avatar", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::seq(vec![Effect::pump_self(1, 1), damage_each_opponent(1)]),
        )
        .with_text("Whenever you cast a noncreature spell, Gandalf gets +1/+1 until end of turn and deals 1 damage to each opponent."),
    )
    .with_adventure(
        CardDefinition::sorcery(GANDALF_GOBLINS_BANE_FLAMESHAPE, "Flameshape", "{1}{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(2)),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            condition: Some(control_at_least(
                                ObjectFilter::permanent().subtype("Wizard"),
                                1,
                            )),
                            ..Default::default()
                        },
                    },
                ]),
            ),
    )
}
