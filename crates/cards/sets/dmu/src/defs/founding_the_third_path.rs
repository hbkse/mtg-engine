use crate::helpers::*;
use crate::ids::FOUNDING_THE_THIRD_PATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Founding the Third Path: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — You may cast an instant or sorcery spell with mana value 1 or 2 from your hand without paying its mana cost.
// II — Target player mills four cards.
// III — Exile target instant or sorcery card from your graveyard. Copy it. You may cast the copy.
pub fn card() -> CardDefinition {
    CardDefinition::saga(FOUNDING_THE_THIRD_PATH, "Founding the Third Path", "{1}{U}")
        .with_ability(Ability::read_ahead())
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                // Rule 608.2g: cast while the chapter resolves.
                // The spell as cast (601.3, 716.3: an Adventure, a split
                // card's half), not the card.
                Effect::cast_any_number(
                    Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    true,
                )
                .casting_spells(
                    ObjectFilter::spell()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .min_mana_value(1)
                        .max_mana_value(2),
                )
                .cast_up_to(1),
            )
            .with_text("I — You may cast an instant or sorcery spell with mana value 1 or 2 from your hand without paying its mana cost."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(4),
                },
            )
            .with_text("II — Target player mills four cards."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                // Rules 707.12 / 608.2g: the copy is made in exile and may be
                // cast (paying its costs) while this resolves.
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::cast_copy_of(Objects::named("exiled"), false),
                ]),
            )
            .with_text("III — Exile target instant or sorcery card from your graveyard. Copy it. You may cast the copy."),
        )
}
