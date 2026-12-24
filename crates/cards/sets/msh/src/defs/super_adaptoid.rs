use crate::helpers::*;
use crate::ids::SUPER_ADAPTOID;
use mtg_engine_core::ability::{Ability, Keyword, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact, Supertype::Legendary};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Super-Adaptoid: Super-Adaptoid's power is equal to the number of legendary creatures you control.
// Whenever Super-Adaptoid enters or attacks, choose another target creature. If that creature has haste and Super-Adaptoid doesn't, put a haste counter on Super-Adaptoid. Do the same for flying, first strike, double strike, deathtouch, indestructible, lifelink, menace, reach, trample, and vigilance.
pub fn card() -> CardDefinition {
    // Rule 122.1b: a keyword counter grants its keyword.
    let adapt = |keyword: Keyword, counter: &str| {
        Effect::when(
            Condition::All(vec![
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().with_keyword(keyword),
                },
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().with_keyword(keyword),
                })),
            ]),
            put_counters(Objects::This, named(counter), 1),
        )
    };
    CardDefinition::creature(
        SUPER_ADAPTOID,
        "Super-Adaptoid",
        "{2}",
        &["Robot", "Villain"],
        0,
        2,
    )
    .also_type(Artifact)
    .legendary()
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: count(
            ObjectFilter::creature()
                .supertype(Legendary)
                .you_control(),
        ),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::creature().other()],
            Effect::seq(vec![
                adapt(Haste, "haste"),
                adapt(Flying, "flying"),
                adapt(FirstStrike, "first strike"),
                adapt(DoubleStrike, "double strike"),
                adapt(Deathtouch, "deathtouch"),
                adapt(Indestructible, "indestructible"),
                adapt(Lifelink, "lifelink"),
                adapt(Menace, "menace"),
                adapt(Reach, "reach"),
                adapt(Trample, "trample"),
                adapt(Vigilance, "vigilance"),
            ]),
        )
        .with_text("Whenever Super-Adaptoid enters or attacks, choose another target creature. If that creature has haste and Super-Adaptoid doesn't, put a haste counter on Super-Adaptoid. Do the same for flying, first strike, double strike, deathtouch, indestructible, lifelink, menace, reach, trample, and vigilance."),
    )
}
