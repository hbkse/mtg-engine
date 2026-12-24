use crate::helpers::*;
use crate::ids::GRIM_DRAUGR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};

// Grim Draugr: {1}{S}: This creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except by two or more creatures. {S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_DRAUGR,
        "Grim Draugr",
        "{2}{B}",
        &["Zombie", "Berserker"],
        3,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{S}")],
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("{1}{S}: This creature gets +1/+0 and gains menace until end of turn."),
    )
}
