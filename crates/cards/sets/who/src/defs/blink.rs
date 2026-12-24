use crate::helpers::*;
use crate::ids::BLINK;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Blink: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, III — Choose target creature. Its owner shuffles it into their library, then investigates. (They create a Clue token.)
// II, IV — Create a 2/2 black Alien Angel artifact creature token with first strike, vigilance, and "Whenever an opponent casts a creature spell, this token isn't a creature until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::saga(BLINK, "Blink", "{2}{U}{B}")
        .with_ability(
            Ability::chapter(
                &[1, 3],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Shuffled,
                    },
                    Effect::investigate_by(PlayerRef::OwnerOfTarget(0), Amount::Fixed(1)),
                ]),
            )
            .with_text("I, III — Choose target creature. Its owner shuffles it into their library, then investigates."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 4],
                vec![],
                Effect::create_tokens(token("who", token_ids::ALIEN_ANGEL), 1),
            )
            .with_text("II, IV — Create a 2/2 black Alien Angel artifact creature token with first strike, vigilance, and \"Whenever an opponent casts a creature spell, this token isn't a creature until end of turn.\""),
        )
}
