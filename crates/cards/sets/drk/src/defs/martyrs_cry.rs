use crate::ids::MARTYRS_CRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Martyr's Cry: Exile all white creatures. For each creature exiled this way, its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARTYRS_CRY, "Martyr's Cry", "{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::creature().color(Color::White),
            ))
            .named("exiled"),
            Effect::ForEachObject {
                what: Objects::named("exiled"),
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::ItsController,
                    count: Amount::Fixed(1),
                }),
            },
        ]),
    )
}
