use crate::helpers::*;
use crate::ids::RHONASS_LAST_STAND;
use crate::token_ids;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Rhonas's Last Stand: Create a 5/4 green Snake creature token. Lands you control don't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RHONASS_LAST_STAND, "Rhonas's Last Stand", "{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("hou", token_ids::SNAKE_5_4_GREEN), 1),
            // Rule 611.2c: a rule change, so it covers lands that arrive later.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Controller)),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::Controller,
                    StaticAbility::Restriction {
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        restriction: Restriction::DoesntUntap,
                    },
                )),
            },
        ]),
    )
}
