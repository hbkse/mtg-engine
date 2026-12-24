use crate::helpers::*;
use crate::ids::DOLLMAKERS_SHOP_PORCELAIN_GALLERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ControllerFilter;

// Dollmaker's Shop // Porcelain Gallery
// Dollmaker's Shop: Whenever one or more non-Toy creatures you control attack a player, create a 1/1 white Toy artifact creature token.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Porcelain Gallery: Creatures you control have base power and toughness each equal to the number of creatures you control.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = DOLLMAKERS_SHOP_PORCELAIN_GALLERY;
    let creatures = || count(creatures_you_control());
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Dollmaker's Shop", "{1}{W}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::OneOrMore(
                        EventFilter::new(EventKind::Attacked).object(
                            creatures_you_control()
                                .not_subtype("Toy")
                                .attacking_player(ControllerFilter::Any),
                        ),
                    ),
                    vec![],
                    Effect::create_tokens(token("dsk", token_ids::TOY), 1),
                )
                .with_text("Whenever one or more non-Toy creatures you control attack a player, create a 1/1 white Toy artifact creature token."),
            ),
        CardDefinition::enchantment(id, "Porcelain Gallery", "{4}{W}{W}")
            .with_subtypes(&["Room"])
            .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
                filter: creatures_you_control(),
                changes: CharacteristicChanges {
                    set_base_pt_amounts: Some((creatures(), creatures())),
                    ..Default::default()
                },
            })),
    )
}
