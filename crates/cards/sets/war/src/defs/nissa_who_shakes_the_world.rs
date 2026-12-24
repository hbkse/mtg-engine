use crate::helpers::*;
use crate::ids::NISSA_WHO_SHAKES_THE_WORLD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CharacteristicChanges, Effect, ManaProduce, Objects, PlayerRef,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nissa, Who Shakes the World: Whenever you tap a Forest for mana, add an additional {G}.
// +1: Put three +1/+1 counters on up to one target noncreature land you control. Untap it. It becomes a 0/0 Elemental creature with vigilance and haste that's still a land.
// −8: You get an emblem with "Lands you control have indestructible." Search your library for any number of Forest cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NISSA_WHO_SHAKES_THE_WORLD,
        "Nissa, Who Shakes the World",
        "{3}{G}{G}",
        "Nissa",
        5,
    )
    .legendary()
    // Rule 605.1b: a triggered mana ability, resolving at once.
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().subtype("Forest").you_control()),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        )
        .with_text("Whenever you tap a Forest for mana, add an additional {G}."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_type(CardType::Creature)
                    .you_control(),
            )
            .optional()],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(3),
                },
                Effect::Untap(Objects::Target(0)),
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Elemental"]),
                        set_base_pt: Some((0, 0)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Vigilance),
                            Ability::Keyword(Keyword::Haste),
                        ],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("+1: Put three +1/+1 counters on up to one target noncreature land you control. Untap it. It becomes a 0/0 Elemental creature with vigilance and haste that's still a land."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::CreateEmblem {
                    player: PlayerRef::Controller,
                    abilities: vec![Ability::grant(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        Keyword::Indestructible,
                    )],
                },
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().subtype("Forest"),
                    max: Amount::Fixed(i32::MAX),
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                },
            ]),
        )
        .with_text("−8: You get an emblem with \"Lands you control have indestructible.\" Search your library for any number of Forest cards, put them onto the battlefield tapped, then shuffle."),
    )
}
