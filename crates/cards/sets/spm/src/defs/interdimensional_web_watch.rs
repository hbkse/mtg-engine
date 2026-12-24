use crate::helpers::*;
use crate::ids::INTERDIMENSIONAL_WEB_WATCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayUntil};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Interdimensional Web Watch: When this artifact enters, exile the top two cards of your library. Until the end of your next turn, you may play those cards.
// {T}: Add two mana in any combination of colors. Spend this mana only to cast spells from exile.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INTERDIMENSIONAL_WEB_WATCH, "Interdimensional Web Watch", "{4}")
        .with_ability(
            Ability::when_enters(may_play_top(2, None, PlayUntil::EndOfYourNextTurn))
                .with_text("When this artifact enters, exile the top two cards of your library. Until the end of your next turn, you may play those cards."),
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::any_combination(Amount::Fixed(2)),
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().cast_from(FilterZone::Exile)),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ))
}
