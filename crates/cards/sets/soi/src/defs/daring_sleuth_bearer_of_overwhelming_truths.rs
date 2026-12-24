use crate::ids::DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Daring Sleuth: When you sacrifice a Clue, transform this creature.
// // Bearer of Overwhelming Truths: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever this creature deals combat damage to a player, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    let bearer = CardDefinition::creature(
        DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS,
        "Bearer of Overwhelming Truths",
        "",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_color_indicator(&[mtg_engine_core::mana::Color::Blue])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("Whenever this creature deals combat damage to a player, investigate."),
    );
    CardDefinition::creature(
        DARING_SLEUTH_BEARER_OF_OVERWHELMING_TRUTHS,
        "Daring Sleuth",
        "{1}{U}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
            ),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When you sacrifice a Clue, transform this creature."),
    )
    .with_back_face(bearer)
}
