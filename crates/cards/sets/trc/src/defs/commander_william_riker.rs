use crate::helpers::*;
use crate::ids::COMMANDER_WILLIAM_RIKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Commander William Riker: Vigilance, haste
// {1}, {T}: You and target opponent each draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMMANDER_WILLIAM_RIKER,
        "Commander William Riker",
        "{1}{R}{W}",
        &["Human", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("{1}, {T}: You and target opponent each draw two cards."),
    )
}
