use crate::helpers::*;
use crate::ids::RESTORE_BALANCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Restore Balance: Suspend 6—{W}
// Each player chooses a number of lands they control equal to the number of lands controlled by the player who controls the fewest, then sacrifices the rest. Players sacrifice creatures and discard cards the same way.
//
// Two players: "the fewest" is the smaller of your count and your opponent's.
// The active player chooses first, then the other, knowing that (rules 101.4,
// 608.2e); every choice is made before any sacrifice or discard.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): only ever cast through suspend; its
    // color comes from its color indicator (204).
    CardDefinition::sorcery(RESTORE_BALANCE, "Restore Balance", "")
        .with_color_indicator(&[Color::White])
        .spell(
            vec![],
            Effect::seq(vec![
                keep_the_fewest(ObjectFilter::permanent().with_type(CardType::Land))
                    .named("chosen"),
                Effect::sacrifice_by(
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .other_than(Objects::named("chosen")),
                    ),
                    PlayerRef::EachPlayer,
                ),
                keep_the_fewest(ObjectFilter::creature()).named("picked"),
                Effect::sacrifice_by(
                    Objects::Matching(
                        ObjectFilter::creature().other_than(Objects::named("picked")),
                    ),
                    PlayerRef::EachPlayer,
                ),
                keep_the_fewest(ObjectFilter::card_in_hand()).named("chosen last"),
                Effect::DiscardObjects(Objects::Matching(
                    ObjectFilter::card_in_hand().other_than(Objects::named("chosen last")),
                )),
            ]),
        )
        .suspend(6, "{W}")
}
