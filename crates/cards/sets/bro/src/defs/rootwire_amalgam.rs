use crate::helpers::*;
use crate::ids::ROOTWIRE_AMALGAM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Rootwire Amalgam: Prototype {1}{G} — 2/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// {3}{G}{G}, Sacrifice this creature: Create an X/X colorless Golem artifact creature token, where X is three times this creature's power. It gains haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    // Rule 608.2h: its power as it last existed on the battlefield (it was
    // sacrificed to pay the cost).
    let x = Amount::Scaled(
        Box::new(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        }),
        3,
    );
    CardDefinition::creature(
        ROOTWIRE_AMALGAM,
        "Rootwire Amalgam",
        "{5}",
        &["Golem"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{1}{G}", 2, 3)
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{G}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::sized_tokens(
                    token("bro", token_ids::GOLEM_X_X_COLORLESS_ARTIFACT),
                    Amount::Fixed(1),
                    x,
                ).named("created"),
                Effect::gain_keyword(Objects::named("created"), Haste),
            ]),
        )
        .with_text("{3}{G}{G}, Sacrifice this creature: Create an X/X colorless Golem artifact creature token, where X is three times this creature's power. It gains haste until end of turn. Activate only as a sorcery."),
    )
}
