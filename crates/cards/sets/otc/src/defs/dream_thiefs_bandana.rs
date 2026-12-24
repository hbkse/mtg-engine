use crate::ids::DREAM_THIEFS_BANDANA;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dream-Thief's Bandana: Whenever equipped creature deals combat damage to a player, look at the top card of their library, then exile it face down. For as long as it remains exiled, you may play it, and mana of any type can be spent to cast that spell.
// Equip {1}
pub fn card() -> CardDefinition {
    let top_card = || Objects::TopOfLibrary {
        of: PlayerRef::Triggering,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::equipment(DREAM_THIEFS_BANDANA, "Dream-Thief's Bandana", "{2}", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::LookAt {
                        what: top_card(),
                        player: PlayerRef::Controller,
                    },
                    Effect::ExileFaceDown(top_card()).named("exiled"),
                    // Ruling: you may look at it, even once the Equipment
                    // has left the battlefield.
                    Effect::MayLookWhileExiled {
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                    },
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            any_mana: true,
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, look at the top card of their library, then exile it face down. For as long as it remains exiled, you may play it, and mana of any type can be spent to cast that spell."),
        )
}
