use crate::helpers::*;
use crate::ids::PROSPERITY_TYCOON;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Indestructible, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Prosperity Tycoon: When this creature enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// {2}, Sacrifice a token: This creature gains indestructible until end of turn. Tap it. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROSPERITY_TYCOON,
        "Prosperity Tycoon",
        "{3}{W}",
        &["Human", "Noble"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            create_mercenary(Amount::Fixed(1)),
        )
        .with_text("When this creature enters, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\""),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().token(true).you_control()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("{2}, Sacrifice a token: This creature gains indestructible until end of turn. Tap it."),
    )
}
