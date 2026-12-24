use crate::helpers::*;
use crate::ids::COURT_OF_GRACE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Court of Grace: When this enchantment enters, you become the monarch.
// At the beginning of your upkeep, create a 1/1 white Spirit creature token with flying. If you're the monarch, create a 4/4 white Angel creature token with flying instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COURT_OF_GRACE, "Court of Grace", "{2}{W}{W}")
        .with_ability(
            Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
                .with_text("When this enchantment enters, you become the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // "Instead" is settled as the ability resolves.
                Effect::if_else(
                    Condition::you_are_the_monarch(),
                    Effect::create_tokens(token("cmr", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
                    Effect::create_tokens(token("cmr", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
                ),
            )
            .with_text("At the beginning of your upkeep, create a 1/1 white Spirit creature token with flying. If you're the monarch, create a 4/4 white Angel creature token with flying instead."),
        )
}
