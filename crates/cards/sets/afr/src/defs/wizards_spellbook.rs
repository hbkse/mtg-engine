use crate::helpers::*;
use crate::ids::WIZARDS_SPELLBOOK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wizard's Spellbook: {T}: Exile target instant or sorcery card from a graveyard. Roll a d20. Activate only as a sorcery.
// 1—9 | Copy that card. You may cast the copy.
// 10—19 | Copy that card. You may cast the copy by paying {1} rather than paying its mana cost.
// 20 | Copy each card exiled with this artifact. You may cast any number of the copies without paying their mana costs.
pub fn card() -> CardDefinition {
    let copy_it = |free| Effect::cast_copy_of(Objects::named("exiled"), free);
    CardDefinition::artifact(WIZARDS_SPELLBOOK, "Wizard's Spellbook", "{5}{U}{U}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Instant)
                        .with_type(CardType::Sorcery),
                )],
                Effect::seq(vec![
                    // Rule 607.2a: linked to the last line.
                    Effect::ExileWithSource(Objects::Target(0)).named("exiled"),
                    // Rules 706.3a / 707.12.
                    Effect::roll_die(
                        20,
                        vec![
                            (1, 9, copy_it(false)),
                            (10, 19, copy_it(false).copy_cast_by(vec![mana("{1}")])),
                            (
                                20,
                                20,
                                Effect::cast_copies_free(Objects::ExiledWithThis, u32::MAX),
                            ),
                        ],
                    ),
                ]),
            )
            .with_text("{T}: Exile target instant or sorcery card from a graveyard. Roll a d20. Activate only as a sorcery."),
        )
}
