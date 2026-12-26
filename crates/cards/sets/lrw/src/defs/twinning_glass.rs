use crate::helpers::*;
use crate::ids::TWINNING_GLASS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Twinning Glass: {1}, {T}: You may cast a spell from your hand without paying its mana cost if it has the same name as a spell that was cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TWINNING_GLASS, "Twinning Glass", "{4}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            // Rule 201.2: the same name as a spell cast this turn by anyone,
            // though it has left the stack. Rule 608.2g: one spell, cast as
            // this resolves.
            Effect::may_cast(Objects::Matching(ObjectFilter::card_in_hand().you_own()), true)
                .casting_spells(ObjectFilter::spell().shares_with_events(
                    SharedQuality::Name,
                    mtg_engine_core::event::EventFilter::new(
                        mtg_engine_core::event::EventKind::SpellCast,
                    ),
                    mtg_engine_core::event::Window::ThisTurn,
                )),
        )
        .with_text("{1}, {T}: You may cast a spell from your hand without paying its mana cost if it has the same name as a spell that was cast this turn."),
    )
}
