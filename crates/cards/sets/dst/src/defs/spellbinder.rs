use crate::helpers::*;
use crate::ids::SPELLBINDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Spellbinder: Imprint — When this Equipment enters, you may exile an instant card from your hand.
// Whenever equipped creature deals combat damage to a player, you may copy the exiled card. If you do, you may cast the copy without paying its mana cost.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPELLBINDER, "Spellbinder", "{3}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{4}"))
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Controller),
            filter: ObjectFilter::card_in_hand().with_type(CardType::Instant),
            min: 0,
            max: 1,
            destination: CardDestination::ExileWithSource,
            rest: RestDestination::Stay,
            together: vec![],
        }).with_text("Imprint — When this Equipment enters, you may exile an instant card from your hand."))
.with_ability(Ability::triggered(equipped_hits_player(), vec![], Effect::Optional { effect: Box::new(Effect::cast_copy_of(Objects::ExiledWithThis, true)) }).with_text("Whenever equipped creature deals combat damage to a player, you may copy the exiled card. If you do, you may cast the copy without paying its mana cost."))
}
