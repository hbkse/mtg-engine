use crate::ids::POLLEN_LULLABY;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Pollen Lullaby: Prevent all combat damage that would be dealt this turn. Clash with an opponent. If you win, creatures that player controls don't untap during the player's next untap step. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(POLLEN_LULLABY, "Pollen Lullaby", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 615.1a, 611.2c: covers creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
            Effect::clash(),
            // "That player" is the opponent clashed with. Rule 611.2c: a rule
            // for them through their next untap step, so creatures that
            // arrive later are covered too.
            Effect::when(
                Condition::won_clash(),
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::EachOpponent)),
                    effect: Box::new(Effect::player_gets(
                        PlayerRef::EachOpponent,
                        StaticAbility::Restriction {
                            filter: ObjectFilter::creature().you_control(),
                            restriction: Restriction::DoesntUntap,
                        },
                    )),
                },
            ),
        ]),
    )
}
