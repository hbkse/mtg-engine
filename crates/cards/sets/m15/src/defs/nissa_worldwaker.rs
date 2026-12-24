use crate::helpers::*;
use crate::ids::NISSA_WORLDWAKER;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nissa, Worldwaker: +1: Target land you control becomes a 4/4 Elemental creature with trample. It's still a land.
// +1: Untap up to four target Forests.
// −7: Search your library for any number of basic land cards, put them onto the battlefield, then shuffle. Those lands become 4/4 Elemental creatures with trample. They're still lands.
pub fn card() -> CardDefinition {
    // Rule 611.2a: an effect from a resolving ability with no duration
    // lasts indefinitely.
    let elemental = |what: Objects| Effect::Continuous {
        what,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            add_types: vec![CardType::Creature],
            add_subtypes: vec!["Elemental".into()],
            set_base_pt: Some((4, 4)),
            add_abilities: vec![Ability::Keyword(Trample)],
            ..Default::default()
        }),
        until_end_of_turn: false,
    };
    CardDefinition::planeswalker(
        NISSA_WORLDWAKER,
        "Nissa, Worldwaker",
        "{3}{G}{G}",
        "Nissa",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(1, vec![land_you_control()], elemental(Objects::Target(0)))
            .with_text("+1: Target land you control becomes a 4/4 Elemental creature with trample. It's still a land."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .subtype("Forest"),
            )
            .up_to(Amount::Fixed(4))],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("+1: Untap up to four target Forests."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::seq(vec![
                search_basic_lands(u32::MAX, CardDestination::Battlefield).named("found"),
                elemental(Objects::named("found")),
            ]),
        )
        .with_text("−7: Search your library for any number of basic land cards, put them onto the battlefield, then shuffle. Those lands become 4/4 Elemental creatures with trample. They're still lands."),
    )
}
