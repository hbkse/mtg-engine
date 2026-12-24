use crate::helpers::*;
use crate::ids::ICEHIDE_TROLL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Icehide Troll: {S}{S}: This creature gets +2/+0 and gains indestructible until end of turn. Tap it. (Damage and effects that say "destroy" don't destroy it. {S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICEHIDE_TROLL,
        "Icehide Troll",
        "{2}{G}",
        &["Troll", "Warrior"],
        2,
        3,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated(
            vec![mana("{S}{S}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text(
            "{S}{S}: This creature gets +2/+0 and gains indestructible until end of turn. Tap it.",
        ),
    )
}
