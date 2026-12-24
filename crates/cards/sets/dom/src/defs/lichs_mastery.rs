use crate::ids::LICHS_MASTERY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lich's Mastery: Hexproof
// You can't lose the game.
// Whenever you gain life, draw that many cards.
// Whenever you lose life, for each 1 life you lost, exile a permanent you control or a card from your hand or graveyard.
// When Lich's Mastery leaves the battlefield, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LICHS_MASTERY, "Lich's Mastery", "{3}{B}{B}{B}")
        .legendary()
        .with_keywords(&[Keyword::Hexproof])
        // Rule 104.2b: an opponent's "you win the game" still ends it
        // (ruling).
        .with_ability(Ability::Static(StaticAbility::cant_lose(Who::You)))
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever you gain life, draw that many cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::loses_life(Who::You),
                vec![],
                Effect::seq(vec![
                    // Ruling: with fewer than that many, everything that can
                    // be is exiled (Lich's Mastery itself among them).
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            ObjectFilter::permanent().you_control(),
                            ObjectFilter::card_in_hand().you_own(),
                            ObjectFilter::card_in_graveyard().you_own(),
                        ]),
                        count: Amount::EventAmount,
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever you lose life, for each 1 life you lost, exile a permanent you control or a card from your hand or graveyard."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![],
                Effect::LoseGame {
                    player: PlayerRef::Controller,
                },
            )
            .with_text("When Lich's Mastery leaves the battlefield, you lose the game."),
        )
}
