use crate::ids::OKETRAS_LAST_MERCY;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Oketra's Last Mercy: Your life total becomes equal to your starting life total. Lands you control don't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OKETRAS_LAST_MERCY, "Oketra's Last Mercy", "{1}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::StartingLife,
            },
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
