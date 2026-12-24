use crate::ids::NELLY_BORCA_IMPULSIVE_ACCUSER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nelly Borca, Impulsive Accuser: Vigilance
// Whenever Nelly Borca attacks, suspect target creature. Then goad all suspected creatures. (A suspected creature has menace and can't block.)
// Whenever one or more creatures an opponent controls deal combat damage to one or more of your opponents, you and the controller of those creatures each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NELLY_BORCA_IMPULSIVE_ACCUSER,
        "Nelly Borca, Impulsive Accuser",
        "{2}{R}{W}",
        &["Human", "Detective"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::suspect(Objects::Target(0)),
                Effect::goad(Objects::Matching(
                    ObjectFilter::creature().suspected(true),
                )),
            ]),
        )
        .with_text("Whenever Nelly Borca attacks, suspect target creature. Then goad all suspected creatures."),
    )
    .with_ability(
        Ability::triggered(
            // The one opponent, dealt damage by their own creatures.
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Opponent, Some(true))
                    .source(ObjectFilter::creature().opponent_controls()),
            ),
            vec![],
            // You and that opponent, who controls those creatures.
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever one or more creatures an opponent controls deal combat damage to one or more of your opponents, you and the controller of those creatures each draw a card."),
    )
}
