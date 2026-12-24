use crate::helpers::*;
use crate::ids::WORMWOOD_DRYAD;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Wormwood Dryad: {G}: This creature gains forestwalk until end of turn and deals 1 damage to you. (It can't be blocked as long as defending player controls a Forest.)
// {B}: This creature gains swampwalk until end of turn and deals 1 damage to you. (It can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    let walk = |mana: &str, keyword: Keyword, text: &str| {
        Ability::activated(
            vec![Cost::Mana(cost(mana))],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, keyword),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            ]),
        )
        .with_text(text)
    };
    CardDefinition::creature(WORMWOOD_DRYAD, "Wormwood Dryad", "{2}{G}", &["Dryad"], 3, 1)
        .with_ability(walk(
            "{G}",
            Keyword::Forestwalk,
            "{G}: This creature gains forestwalk until end of turn and deals 1 damage to you.",
        ))
        .with_ability(walk(
            "{B}",
            Keyword::Swampwalk,
            "{B}: This creature gains swampwalk until end of turn and deals 1 damage to you.",
        ))
}
