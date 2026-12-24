use crate::helpers::*;
use crate::ids::KEEN_DUELIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keen Duelist: At the beginning of your upkeep, you and target opponent each reveal the top card of your library. You each lose life equal to the mana value of the card revealed by the other player. You each put the card you revealed into your hand.
pub fn card() -> CardDefinition {
    let top = |of: PlayerRef| Objects::TopOfLibrary {
        of,
        count: Box::new(Amount::Fixed(1)),
    };
    let loses_by = |loser: PlayerRef, other: PlayerRef| Effect::LoseLife {
        player: loser,
        amount: Amount::Quantity {
            of: top(other),
            what: Quantity::ManaValue,
        },
    };
    let (you, them) = (PlayerRef::Controller, PlayerRef::Target(0));
    CardDefinition::creature(KEEN_DUELIST, "Keen Duelist", "{1}{B}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::Reveal(top(you)),
                    Effect::Reveal(top(them)),
                    loses_by(you, them),
                    loses_by(them, you),
                    Effect::ReturnToHand(top(you)),
                    Effect::ReturnToHand(top(them)),
                ]),
            )
            .with_text("At the beginning of your upkeep, you and target opponent each reveal the top card of your library. You each lose life equal to the mana value of the card revealed by the other player. You each put the card you revealed into your hand."),
        )
}
