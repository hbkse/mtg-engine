use crate::helpers::*;
use crate::ids::LIEUTENANT_NYOTA_UHURA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lieutenant Nyota Uhura: Strange new worlds — {4}, {T}: Target opponent exiles the top X cards of their library, where X is the number of differently named lands you control. You may cast an instant or sorcery spell from among them without paying its mana cost. Then that player puts the rest on the bottom of their library in a random order.
pub fn card() -> CardDefinition {
    let names = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    CardDefinition::creature(
        LIEUTENANT_NYOTA_UHURA,
        "Lieutenant Nyota Uhura",
        "{2}{U}",
        &["Human", "Officer"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(names()),
                })
                .named("exiled"),
                // Rule 608.2g: cast while this resolves.
                Effect::CastAnyNumber {
                    what: Objects::named("exiled"),
                    free: true,
                    max: Some(1),
                    play_lands: false,
                    spells: Some(instant_or_sorcery_spell()),
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                },
                Effect::PutIntoLibrary {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                    ),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Strange new worlds — {4}, {T}: Target opponent exiles the top X cards of their library, where X is the number of differently named lands you control. You may cast an instant or sorcery spell from among them without paying its mana cost. Then that player puts the rest on the bottom of their library in a random order."),
    )
}
