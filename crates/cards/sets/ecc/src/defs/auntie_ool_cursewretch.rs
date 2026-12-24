use crate::helpers::*;
use crate::ids::AUNTIE_OOL_CURSEWRETCH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Auntie Ool, Cursewretch: Ward—Blight 2. (To blight 2, a player puts two -1/-1 counters on a creature they control.)
// Whenever one or more -1/-1 counters are put on a creature, draw a card if you control that creature. If you don't control it, its controller loses 1 life.
pub fn card() -> CardDefinition {
    // Whoever controls it now, or did as it last existed (rule 608.2h).
    let you_control_it = Condition::Matches {
        what: Objects::Triggering,
        filter: ObjectFilter::in_zone(FilterZone::Any).you_control(),
    };
    // Rules 702.21a / 701.68b: the player blights 2 if they can and choose
    // to; otherwise the spell or ability is countered.
    let mut ward = Ability::triggered(
        Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
        vec![],
        Effect::Blight {
            player: PlayerRef::Triggering,
            count: Amount::Fixed(2),
            optional: true,
            then: None,
            otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
        },
    )
    .with_text("Ward—Blight 2.");
    if let Ability::Triggered(t) = &mut ward {
        t.ward = true;
    }
    CardDefinition::creature(
        AUNTIE_OOL_CURSEWRETCH,
        "Auntie Ool, Cursewretch",
        "{1}{B}{R}{G}",
        &["Goblin", "Warlock"],
        4,
        4,
    )
    .legendary()
    .with_ability(ward)
    .with_ability(
        Ability::triggered(
            minus_one_counters_put_on_a_creature(),
            vec![],
            Effect::if_else(
                you_control_it,
                Effect::draw(1),
                Effect::LoseLife {
                    player: PlayerRef::ControllerOf(That::Triggering),
                    amount: Amount::Fixed(1),
                },
            ),
        )
        .with_text("Whenever one or more -1/-1 counters are put on a creature, draw a card if you control that creature. If you don't control it, its controller loses 1 life."),
    )
}
