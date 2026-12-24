use crate::helpers::*;
use crate::ids::JETFIRE_INGENIOUS_SCIENTIST_JETFIRE_AIR_GUARDIAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::{Color, ManaRestriction, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jetfire, Ingenious Scientist: More Than Meets the Eye {3}{U} (You may cast this card converted for {3}{U}.)
// Flying
// Remove one or more +1/+1 counters from among artifacts you control: Target player adds that much {C}. This mana can't be spent to cast nonartifact spells. Convert Jetfire.
// Jetfire, Air Guardian: Living metal (During your turn, this Vehicle is also a creature.)
// Flying
// {U}{U}{U}: Convert Jetfire, then adapt 3. (If it has no +1/+1 counters on it, put three +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JETFIRE_INGENIOUS_SCIENTIST_JETFIRE_AIR_GUARDIAN,
        "Jetfire, Ingenious Scientist",
        "{4}{U}",
        &["Robot"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{3}{U}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rules 107.3a / 602.2b: the number removed is announced as it's
        // activated; 605.1a: it targets, so it isn't a mana ability.
        Ability::activated(
            vec![Cost::RemoveCountersFrom {
                from: ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
                counter: Some(CounterKind::PlusOnePlusOne),
                count: Amount::X,
                one_object: false,
            }],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ForEachPlayer {
                    players: PlayerRef::Target(0),
                    effect: Box::new(Effect::ProduceMana {
                        mana: ManaProduce::ChoiceCounted {
                            options: vec![ManaType::Colorless],
                            count: Amount::X,
                        },
                        // Rule 106.6.
                        restriction: Some(ManaRestriction::cant_cast_nonartifact_spells()),
                        rider: None,
                        persistent: false,
                    }),
                },
                Effect::Convert(Objects::This),
            ]),
        )
        .x_at_least(1)
        .with_text("Remove one or more +1/+1 counters from among artifacts you control: Target player adds that much {C}. This mana can't be spent to cast nonartifact spells. Convert Jetfire."),
    )
    .with_back_face(
        CardDefinition::artifact(
            JETFIRE_INGENIOUS_SCIENTIST_JETFIRE_AIR_GUARDIAN,
            "Jetfire, Air Guardian",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_color_indicator(&[Color::Blue])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{U}{U}{U}")],
                vec![],
                Effect::seq(vec![Effect::Convert(Objects::This), Effect::adapt(3)]),
            )
            .with_text("{U}{U}{U}: Convert Jetfire, then adapt 3."),
        ),
    )
}
