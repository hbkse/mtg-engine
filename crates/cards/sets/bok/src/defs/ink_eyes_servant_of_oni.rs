use crate::helpers::*;
use crate::ids::INK_EYES_SERVANT_OF_ONI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ink-Eyes, Servant of Oni: Ninjutsu {3}{B}{B} ({3}{B}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever Ink-Eyes deals combat damage to a player, you may put target creature card from that player's graveyard onto the battlefield under your control.
// {1}{B}: Regenerate Ink-Eyes.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INK_EYES_SERVANT_OF_ONI, "Ink-Eyes, Servant of Oni", "{4}{B}{B}", &["Rat", "Ninja"], 5, 4)
.legendary()
.with_ability(Ability::ninjutsu("{3}{B}{B}"))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature).owned_by(ControllerFilter::TriggeringPlayer))], Effect::Optional { effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))) }).with_text("Whenever Ink-Eyes deals combat damage to a player, you may put target creature card from that player's graveyard onto the battlefield under your control."))
.with_ability(
            Ability::activated(vec![mana("{1}{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{1}{B}: Regenerate Ink-Eyes."),
        )
}
