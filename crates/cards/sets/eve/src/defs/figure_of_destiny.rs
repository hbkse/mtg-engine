use crate::helpers::*;
use crate::ids::FIGURE_OF_DESTINY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Figure of Destiny: {R/W}: This creature becomes a Kithkin Spirit with base power and toughness 2/2.
// {R/W}{R/W}{R/W}: If this creature is a Spirit, it becomes a Kithkin Spirit Warrior with base power and toughness 4/4.
// {R/W}{R/W}{R/W}{R/W}{R/W}{R/W}: If this creature is a Warrior, it becomes a Kithkin Spirit Warrior Avatar with base power and toughness 8/8, flying, and first strike.
pub fn card() -> CardDefinition {
    // Rules 613.1d / 613.4b / 611.2a: with no duration, for as long as it's
    // on the battlefield.
    let becomes = |subtypes: &[&str], pt: (i32, i32), abilities: Vec<Ability>| Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_subtypes: Some(strings(subtypes)),
            set_base_pt: Some(pt),
            add_abilities: abilities,
            ..Default::default()
        }),
        until_end_of_turn: false,
    };
    // Checked as the ability resolves.
    let if_it_is = |subtype: &str, effect: Effect| {
        Effect::when(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().subtype(subtype),
            },
            effect,
        )
    };
    CardDefinition::creature(FIGURE_OF_DESTINY, "Figure of Destiny", "{R/W}", &["Kithkin"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{R/W}")],
                vec![],
                becomes(&["Kithkin", "Spirit"], (2, 2), vec![]),
            )
            .with_text("{R/W}: This creature becomes a Kithkin Spirit with base power and toughness 2/2."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R/W}{R/W}{R/W}")],
                vec![],
                if_it_is("Spirit", becomes(&["Kithkin", "Spirit", "Warrior"], (4, 4), vec![])),
            )
            .with_text("{R/W}{R/W}{R/W}: If this creature is a Spirit, it becomes a Kithkin Spirit Warrior with base power and toughness 4/4."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R/W}{R/W}{R/W}{R/W}{R/W}{R/W}")],
                vec![],
                if_it_is(
                    "Warrior",
                    becomes(
                        &["Kithkin", "Spirit", "Warrior", "Avatar"],
                        (8, 8),
                        vec![
                            Ability::Keyword(Keyword::Flying),
                            Ability::Keyword(Keyword::FirstStrike),
                        ],
                    ),
                ),
            )
            .with_text("{R/W}{R/W}{R/W}{R/W}{R/W}{R/W}: If this creature is a Warrior, it becomes a Kithkin Spirit Warrior Avatar with base power and toughness 8/8, flying, and first strike."),
        )
}
