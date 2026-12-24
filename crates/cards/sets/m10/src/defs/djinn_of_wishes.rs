use crate::helpers::*;
use crate::ids::DJINN_OF_WISHES;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Djinn of Wishes: Flying
// This creature enters with three wish counters on it.
// {2}{U}{U}, Remove a wish counter from this creature: Reveal the top card of your library. You may play that card without paying its mana cost. If you don't, exile it.
pub fn card() -> CardDefinition {
    let wish = || CounterKind::Named("wish".to_string());
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        DJINN_OF_WISHES,
        "Djinn of Wishes",
        "{3}{U}{U}",
        &["Djinn"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: wish(),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(cost("{2}{U}{U}")),
                Cost::RemoveCounters {
                    counter: wish(),
                    count: 1,
                },
            ],
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                // Rules 608.2g / 305.9: a land is played as its controller's
                // land play (if they can), anything else cast if able.
                // Either way "cast" counts 1 if it was played.
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    },
                    // Declined, nothing was played.
                    Effect::Optional {
                        effect: Box::new(Effect::PlayLand(top())),
                    },
                    Effect::CastIfAble {
less: 0,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: None,
                        spells: None,
                        what: top(),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                    },
                ).named("cast"),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("cast"),
                        n: 0,
                    },
                    Effect::exile(top()),
                ),
            ]),
        )
        .with_text("{2}{U}{U}, Remove a wish counter from this creature: Reveal the top card of your library. You may play that card without paying its mana cost. If you don't, exile it."),
    )
}
