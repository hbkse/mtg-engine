use crate::helpers::*;
use crate::ids::MEANDERS_GUIDE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Meanders Guide: Whenever this creature attacks, you may tap another untapped Merfolk you control. When you do, return target creature card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    let untapped_merfolk = || {
        ObjectFilter::permanent()
            .you_control()
            .subtype("Merfolk")
            .tapped(false)
            .other()
    };
    CardDefinition::creature(
        MEANDERS_GUIDE,
        "Meanders Guide",
        "{2}{W}",
        &["Merfolk", "Scout"],
        3,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::when(
            // The tapping can be done only with a Merfolk to tap.
            you_control_one(untapped_merfolk()),
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ChooseObjects { add_to_chosen: false,
                        chooser: PlayerRef::Controller,
                        filter: untapped_merfolk(),
                        count: mtg_engine_core::effect::Amount::Fixed(1),
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    Effect::Tap(Objects::named("chosen")),
                    // Rule 603.12: "when you do", a reflexive trigger.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            creature_card_in_your_graveyard().max_mana_value(3),
                        )],
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        }),
                    },
                ])),
            },
        ))
        .with_text("Whenever this creature attacks, you may tap another untapped Merfolk you control. When you do, return target creature card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
