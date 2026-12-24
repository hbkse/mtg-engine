use crate::helpers::*;
use crate::ids::ELUGE_THE_SHORELESS_SEA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Eluge, the Shoreless Sea: Eluge's power and toughness are each equal to the number of Islands you control.
// Whenever Eluge enters or attacks, put a flood counter on target land. It's an Island in addition to its other types for as long as it has a flood counter on it.
// The first instant or sorcery spell you cast each turn costs {U} (or {1}) less to cast for each land you control with a flood counter on it.
pub fn card() -> CardDefinition {
    let islands = || count(ObjectFilter::permanent().subtype("Island").you_control());
    let land = || ObjectFilter::permanent().with(Predicate::Type(vec![CardType::Land]));
    CardDefinition::creature(
        ELUGE_THE_SHORELESS_SEA,
        "Eluge, the Shoreless Sea",
        "{1}{U}{U}{U}",
        &["Elemental", "Fish"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: islands(),
            toughness: islands(),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::attacks(ObjectFilter::attached_self()),
            ]),
            vec![TargetSpec::object(land())],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("flood"), 1),
                // Rule 611.2b: over once it has no flood counter; 305.7
                // doesn't apply (an added land type), 305.6 gives it the
                // Island's mana ability.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: land().with_counter(named("flood")),
                    },
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_subtypes: vec!["Island".to_string()],
                            ..Default::default()
                        }),
                        // `ForAsLongAs` replaces the "until end of turn"
                        // duration with its own.
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("Whenever Eluge enters or attacks, put a flood counter on target land. It's an Island in addition to its other types for as long as it has a flood counter on it."),
    )
    // Rules 601.2f / 118.7c: the first instant or sorcery spell each turn,
    // counting itself (601.2i); each {U} past the cost's {U} reduces {1}.
    .with_ability(Ability::Static(StaticAbility::cost_reduction_mana_per(
        ObjectFilter::spell().nth_among_spells_this_turn(1, instant_or_sorcery_spell()),
        "{U}",
        land().you_control().with_counter(named("flood")),
    )))
}
