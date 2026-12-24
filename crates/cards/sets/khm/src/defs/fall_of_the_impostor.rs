use crate::helpers::*;
use crate::ids::FALL_OF_THE_IMPOSTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fall of the Impostor: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Put a +1/+1 counter on up to one target creature.
// III — Exile a creature with the greatest power among creatures target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::saga(FALL_OF_THE_IMPOSTOR, "Fall of the Impostor", "{1}{G}{W}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::creature().optional()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text("I, II — Put a +1/+1 counter on up to one target creature."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        add_to_chosen: false,
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::creature()
                            .controlled_by_target(0)
                            .greatest_power_among_its_controllers(),
                        count: Amount::Fixed(1),
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                ]),
            )
            .with_text("III — Exile a creature with the greatest power among creatures target opponent controls."),
        )
}
