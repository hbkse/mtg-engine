use crate::helpers::*;
use crate::ids::OBELISK_OF_ALARA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Obelisk of Alara: {1}{W}, {T}: You gain 5 life.
// {1}{U}, {T}: Draw a card, then discard a card.
// {1}{B}, {T}: Target creature gets -2/-2 until end of turn.
// {1}{R}, {T}: This artifact deals 3 damage to target player or planeswalker.
// {1}{G}, {T}: Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBELISK_OF_ALARA, "Obelisk of Alara", "{6}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::Tap],
                vec![],
                Effect::gain_life(5),
            )
            .with_text("{1}{W}, {T}: You gain 5 life."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: Some(Amount::Fixed(1)),
                    },
                ]),
            )
            .with_text("{1}{U}, {T}: Draw a card, then discard a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, -2, -2),
            )
            .with_text("{1}{B}, {T}: Target creature gets -2/-2 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(3, 0),
            )
            .with_text(
                "{1}{R}, {T}: This artifact deals 3 damage to target player or planeswalker.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 4, 4),
            )
            .with_text("{1}{G}, {T}: Target creature gets +4/+4 until end of turn."),
        )
}
