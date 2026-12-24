use crate::ids::GASTAL_RAIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gastal Raider: Start your engines!
// When this creature enters, target opponent reveals their hand. You choose an instant or sorcery card from it. That player discards that card.
// Max speed — This creature gets +1/+1 and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GASTAL_RAIDER,
        "Gastal Raider",
        "{2}{B}",
        &["Vampire", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand().any_type(&[CardType::Instant, CardType::Sorcery]),
            min: 1,
            max: 1,
            destination: CardDestination::Graveyard,
            rest: RestDestination::Stay,
            together: vec![],
            },
        )
        .with_text("When this creature enters, target opponent reveals their hand. You choose an instant or sorcery card from it. That player discards that card."),
    )
    .with_ability(Ability::max_speed(Ability::anthem(
        ObjectFilter::attached_self(),
        1,
        1,
    )))
    .with_ability(Ability::max_speed(Ability::Keyword(Keyword::Menace)))
}
