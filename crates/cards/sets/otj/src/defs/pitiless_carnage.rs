use crate::ids::PITILESS_CARNAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pitiless Carnage: Sacrifice any number of permanents you control, then draw that many cards.
// Plot {1}{B}{B} (You may pay {1}{B}{B} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PITILESS_CARNAGE, "Pitiless Carnage", "{3}{B}")
        .with_ability(Ability::plot("{1}{B}{B}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().you_control(),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("sacrificed"),
                },
            ]),
        )
}
