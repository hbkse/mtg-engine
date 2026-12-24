use crate::helpers::*;
use crate::ids::TEMPORAL_FIRESTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};

// Temporal Firestorm: Kicker {1}{W} and/or {1}{U} (You may pay an additional {1}{W} and/or {1}{U} as you cast this spell.)
// Choose up to X creatures and/or planeswalkers you control, where X is the number of times this spell was kicked. Those permanents phase out.
// Temporal Firestorm deals 5 damage to each creature and each planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TEMPORAL_FIRESTORM, "Temporal Firestorm", "{3}{R}{R}")
        .with_ability(Ability::kicker("{1}{W}"))
        .with_ability(Ability::kicker("{1}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 608.2d / 702.33d: X is the kicker costs paid.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: creature_or_planeswalker().you_control(),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::TimesKicked,
                    },
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                // Rule 702.26b: phased-out permanents are treated as though
                // they don't exist, so the damage misses them.
                Effect::phase_out(Objects::named("chosen")),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(creature_or_planeswalker()),
                    amount: Amount::Fixed(5),
                },
            ]),
        )
}
