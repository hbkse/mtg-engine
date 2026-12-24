use crate::ids::REVERENT_MANTRA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Reverent Mantra: You may exile a white card from your hand rather than pay this spell's mana cost.
// Choose a color. All creatures gain protection from the chosen color until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVERENT_MANTRA, "Reverent Mantra", "{3}{W}")
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::exile_cards(
                ObjectFilter::card_in_hand().you_own().color(Color::White),
                1,
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the
                // granted protection (702.16a).
                Effect::gain_ability(
                    Objects::Matching(ObjectFilter::creature()),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
}
