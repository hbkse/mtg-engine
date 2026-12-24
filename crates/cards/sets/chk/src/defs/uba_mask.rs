use crate::ids::UBA_MASK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Uba Mask: If a player would draw a card, that player exiles that card face up instead.
// Each player may play lands and cast spells from among cards they exiled with this artifact this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UBA_MASK, "Uba Mask", "{4}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::Any,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::ThatPlayer,
                count: Box::new(Amount::Fixed(1)),
            }))),
        }))
        .with_ability(Ability::Static(StaticAbility::may_play(
            // Rule 607.2a: the cards that player exiled with it, each the top card
            // of their own library.
            ObjectFilter::card_in_exile()
                .exiled_with_source()
                .entered_zone_this_turn()
                .for_any_player()
                .you_own(),
        )))
}
