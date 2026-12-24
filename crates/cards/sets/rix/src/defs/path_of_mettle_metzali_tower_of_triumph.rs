use crate::helpers::*;
use crate::ids::PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Path of Mettle: When Path of Mettle enters, it deals 1 damage to each creature that doesn't have first strike, double strike, vigilance, or haste.
// Whenever you attack with at least two creatures that have first strike, double strike, vigilance, and/or haste, transform Path of Mettle.
// // Metzali, Tower of Triumph: (Transforms from Path of Mettle.)
// {T}: Add one mana of any color.
// {1}{R}, {T}: Metzali deals 2 damage to each opponent.
// {2}{W}, {T}: Choose a creature at random that attacked this turn. Destroy that creature.
pub fn card() -> CardDefinition {
    let keywords = [
        Keyword::FirstStrike,
        Keyword::DoubleStrike,
        Keyword::Vigilance,
        Keyword::Haste,
    ];
    let none_of = keywords
        .iter()
        .fold(ObjectFilter::creature(), |f, k| f.without_keyword(*k));
    let any_of = ObjectFilter::creature().any_of(
        keywords
            .iter()
            .map(|k| ObjectFilter::creature().with_keyword(*k))
            .collect(),
    );
    CardDefinition::enchantment(
        PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH,
        "Path of Mettle",
        "{R}{W}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(none_of),
            amount: Amount::Fixed(1),
        })
        .with_text("When Path of Mettle enters, it deals 1 damage to each creature that doesn't have first strike, double strike, vigilance, or haste."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, any_of, 2),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Whenever you attack with at least two creatures that have first strike, double strike, vigilance, and/or haste, transform Path of Mettle."),
    )
    .with_back_face(
        CardDefinition::land(
            PATH_OF_METTLE_METZALI_TOWER_OF_TRIUMPH,
            "Metzali, Tower of Triumph",
        )
        .legendary()
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("{1}{R}, {T}: Metzali deals 2 damage to each opponent."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(ObjectFilter::creature().attacked_this_turn()),
                        filter: ObjectFilter::creature(),
                        count: 1,
                    }.named("chosen"),
                    Effect::Destroy(Objects::named("chosen")),
                ]),
            )
            .with_text("{2}{W}, {T}: Choose a creature at random that attacked this turn. Destroy that creature."),
        ),
    )
}
