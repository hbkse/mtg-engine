use crate::ids::ENDURING_ANGEL_ANGELIC_ENFORCER;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

fn you_have_hexproof() -> Ability {
    Ability::Static(StaticAbility::you_have(Ability::Keyword(Keyword::Hexproof)))
}

// Enduring Angel: Flying, double strike
// You have hexproof.
// If your life total would be reduced to 0 or less, instead transform this creature and your life total becomes 3. Then if this creature didn't transform this way, you lose the game.
// // Angelic Enforcer: Flying
// You have hexproof.
// Angelic Enforcer's power and toughness are each equal to your life total.
// Whenever this creature attacks, double your life total.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_ANGEL_ANGELIC_ENFORCER,
        "Enduring Angel",
        "{2}{W}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::DoubleStrike])
    .with_ability(you_have_hexproof())
    // Rules 614.1a / 119.3 / 120.3a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::LifeReducedToZeroOrLess { who: Who::You },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::Transform(Objects::This),
            Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(3),
            },
            // Rule 104.3e.
            Effect::when(
                Condition::Not(Box::new(Condition::Happened {
                    event: EventFilter::new(EventKind::Transformed)
                        .object(ObjectFilter::attached_self()),
                    window: Window::ThisResolution,
                })),
                Effect::LoseGame {
                    player: PlayerRef::Controller,
                },
            ),
        ]))),
    }))
    .with_back_face(
        CardDefinition::creature(
            ENDURING_ANGEL_ANGELIC_ENFORCER,
            "Angelic Enforcer",
            "",
            &["Angel"],
            0,
            0,
        )
        .with_color_indicator(&[Color::White])
        .star_pt(true, true)
        .with_keywords(&[Keyword::Flying])
        .with_ability(you_have_hexproof())
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::LifeOf(PlayerRef::Controller),
                toughness: Amount::LifeOf(PlayerRef::Controller),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::double_life(PlayerRef::Controller),
            )
            .with_text("Whenever this creature attacks, double your life total."),
        ),
    )
}
