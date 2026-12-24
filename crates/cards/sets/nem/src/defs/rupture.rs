use crate::ids::RUPTURE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Rupture: Sacrifice a creature. Rupture deals damage equal to that creature's power to each creature without flying and each player.
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::named("sacrificed"),
        what: Quantity::Power,
    };
    CardDefinition::sorcery(RUPTURE, "Rupture", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            // Rules 120.3 / 608.2h: one damage event, by the sacrificed
            // creature's power as it last existed.
            Effect::DealDamageAtOnce {
                from: Objects::This,
                parts: vec![
                    (
                        DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                        power(),
                    ),
                    (DamageTo::Players(PlayerRef::EachPlayer), power()),
                ],
                also: vec![],
            },
        ]),
    )
}
