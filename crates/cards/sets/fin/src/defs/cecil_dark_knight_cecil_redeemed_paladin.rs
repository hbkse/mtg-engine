use crate::ids::CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Cecil, Dark Knight: Deathtouch
// Darkness — Whenever Cecil deals damage, you lose that much life. Then if your life total is less than or equal to half your starting life total, untap Cecil and transform it.
// // Cecil, Redeemed Paladin: Lifelink
// Protect — Whenever Cecil attacks, other attacking creatures gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN,
        "Cecil, Dark Knight",
        "{B}",
        &["Human", "Knight"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            // Rules 120.4d / 603.2c: all the damage it deals at once, to
            // however many recipients, triggers once with the total.
            Trigger::deals_damage_at_least(ObjectFilter::attached_self(), 1),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                },
                // Life total <= half the starting life total (rounded down).
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(Amount::LifeOf(PlayerRef::Controller)),
                            Box::new(Amount::Half {
                                of: Box::new(Amount::StartingLife),
                                round_up: false,
                            }),
                        ),
                        n: 1,
                    })),
                    Effect::seq(vec![
                        Effect::Untap(Objects::This),
                        Effect::Transform(Objects::This),
                    ]),
                ),
            ]),
        )
        .with_text("Darkness — Whenever Cecil deals damage, you lose that much life. Then if your life total is less than or equal to half your starting life total, untap Cecil and transform it."),
    )
    .with_back_face(
        CardDefinition::creature(
            CECIL_DARK_KNIGHT_CECIL_REDEEMED_PALADIN,
            "Cecil, Redeemed Paladin",
            "",
            &["Human", "Knight"],
            4,
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Lifelink])
        .with_ability(
            Ability::when_attacks(Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().attacking().other()),
                Indestructible,
            ))
            .with_text("Protect — Whenever Cecil attacks, other attacking creatures gain indestructible until end of turn."),
        ),
    )
}
