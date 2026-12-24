use crate::helpers::*;
use crate::ids::ENTREAT_THE_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Entreat the Dead: Return X target creature cards from your graveyard to the battlefield.
// Miracle {X}{B}{B} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ENTREAT_THE_DEAD, "Entreat the Dead", "{X}{X}{B}{B}{B}")
        .with_ability(Ability::miracle("{X}{B}{B}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::X)],
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
}
