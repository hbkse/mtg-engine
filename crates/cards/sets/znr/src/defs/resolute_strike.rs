use crate::ids::RESOLUTE_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Resolute Strike: Target creature gets +2/+2 until end of turn. If it's a Warrior, you may attach an Equipment you control to it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESOLUTE_STRIKE, "Resolute Strike", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Warrior"),
                },
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::permanent().subtype("Equipment").you_control(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Attach {
                        what: Objects::named("chosen"),
                        to: Objects::Target(0),
                    },
                ]),
            ),
        ]),
    )
}
