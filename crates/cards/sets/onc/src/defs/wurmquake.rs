use crate::helpers::*;
use crate::ids::WURMQUAKE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};

// Wurmquake: Corrupted — Create an X/X green Phyrexian Wurm creature token with trample and toxic 1, where X is the amount of mana spent to cast this spell. Then for each opponent with three or more poison counters, you create another one of those tokens.
// Flashback {8}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let wurms = |n: Amount| {
        Effect::sized_tokens(
            token("onc", token_ids::PHYREXIAN_WURM_X_X_GREEN),
            n,
            mana_spent_on(Objects::This),
        )
    };
    let corrupted_opponents = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::poison_counters(PlayerRef::ThatPlayer),
            n: 3,
        }),
    };
    CardDefinition::sorcery(WURMQUAKE, "Wurmquake", "{4}{G}{G}")
        .spell(
            vec![],
            Effect::seq(vec![wurms(Amount::Fixed(1)), wurms(corrupted_opponents)]),
        )
        .with_ability(Ability::flashback("{8}{G}{G}"))
}
