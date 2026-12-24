use crate::helpers::*;
use crate::ids::GUARD_DOGS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, DamageShield, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec};

// Guard Dogs: {2}{W}, {T}: Choose a permanent you control. Prevent all combat damage target creature would deal this turn if it shares a color with that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUARD_DOGS, "Guard Dogs", "{3}{W}", &["Dog"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().you_control(),
                    1,
                ).named("chosen"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().shares(
                            SharedQuality::Color,
                            ObjectFilter::permanent().among(Objects::named("chosen")),
                        ),
                    },
                    DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
                ),
            ]),
        )
        .with_text("{2}{W}, {T}: Choose a permanent you control. Prevent all combat damage target creature would deal this turn if it shares a color with that permanent."),
    )
}
