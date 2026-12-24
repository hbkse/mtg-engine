use crate::helpers::*;
use crate::ids::RAVENOUS_DEMON_ARCHDEMON_OF_GREED;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ravenous Demon: Sacrifice a Human: Transform this creature. Activate only as a sorcery.
// // Archdemon of Greed: Flying, trample
// At the beginning of your upkeep, sacrifice a Human. If you can't, tap this creature and it deals 9 damage to you.
pub fn card() -> CardDefinition {
    let human = || ObjectFilter::permanent().you_control().subtype("Human");
    CardDefinition::creature(RAVENOUS_DEMON_ARCHDEMON_OF_GREED, "Ravenous Demon", "{3}{B}{B}", &["Demon"], 4, 4)
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::SacrificeMatching(human())],
                vec![],
                Effect::Transform(Objects::This),
            )
            .with_text("Sacrifice a Human: Transform this creature. Activate only as a sorcery."),
        )
        .with_back_face(
            CardDefinition::creature(RAVENOUS_DEMON_ARCHDEMON_OF_GREED, "Archdemon of Greed", "", &["Demon"], 9, 9)
                .with_color_indicator(&[Color::Black])
                .with_keywords(&[Keyword::Flying, Keyword::Trample])
                .with_ability(
                    Ability::triggered(
                        Trigger::your_upkeep(),
                        vec![],
                        Effect::if_else(
                            you_control_one(human()),
                            Effect::PlayerSacrifices {
                                player: PlayerRef::Controller,
                                filter: human(),
                                count: Amount::Fixed(1),
                            },
                            Effect::seq(vec![
                                Effect::Tap(Objects::This),
                                Effect::DealDamage {
                                    from: Objects::This,
                                    to: DamageTo::Players(PlayerRef::Controller),
                                    amount: Amount::Fixed(9),
                                },
                            ]),
                        ),
                    )
                    .with_text("At the beginning of your upkeep, sacrifice a Human. If you can't, tap this creature and it deals 9 damage to you."),
                ),
        )
}
