use crate::ids::GISAS_FAVORITE_SHOVEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Gisa's Favorite Shovel: Equipped creature gets +2/+0 and has menace.
// Whenever equipped creature attacks, defending player sacrifices a creature of their choice. If they do, you create a Walker token.
// Equip {4}
//
// The token data has no Walker token, so it's defined here.
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GISAS_FAVORITE_SHOVEL, "Gisa's Favorite Shovel", "{1}{B}", "{4}")
        .legendary()
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::DefendingPlayer,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    }
                    .named("sacrificed"),
                    Effect::when(
                        Condition::AmountAtLeast { amount: Amount::named("sacrificed"), n: 1 },
                        Effect::create_tokens(
                            CardDefinition::creature_token("Walker", &[Color::Black], &["Zombie"], 2, 2),
                            1,
                        ),
                    ),
                ]),
            )
            .with_text("Whenever equipped creature attacks, defending player sacrifices a creature of their choice. If they do, you create a Walker token."),
        )
}
