use crate::helpers::*;
use crate::ids::OPTIMUS_PRIME_HERO_OPTIMUS_PRIME_AUTOBOT_LEADER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Optimus Prime, Hero: More Than Meets the Eye {2}{U}{R}{W} (You may cast this card converted for {2}{U}{R}{W}.)
// At the beginning of each end step, bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
// When Optimus Prime dies, return it to the battlefield converted under its owner's control.
// Optimus Prime, Autobot Leader: Living metal (During your turn, this Vehicle is also a creature.)
// Trample
// Whenever you attack, bolster 2. The chosen creature gains trample until end of turn. When that creature deals combat damage to a player this turn, convert Optimus Prime.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPTIMUS_PRIME_HERO_OPTIMUS_PRIME_AUTOBOT_LEADER,
        "Optimus Prime, Hero",
        "{3}{U}{R}{W}",
        &["Robot"],
        4,
        8,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{2}{U}{R}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::bolster(Amount::Fixed(1)),
        )
        .with_text("At the beginning of each end step, bolster 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::put_onto_battlefield_transformed(
                Objects::Triggering,
                PlayerRef::OwnerOf(That::Triggering),
                None,
            ),
        )
        .with_text("When Optimus Prime dies, return it to the battlefield converted under its owner's control."),
    )
    .with_back_face(
        CardDefinition::artifact(
            OPTIMUS_PRIME_HERO_OPTIMUS_PRIME_AUTOBOT_LEADER,
            "Optimus Prime, Autobot Leader",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 8)
        .with_color_indicator(&[Color::White, Color::Blue, Color::Red])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    Effect::bolster(Amount::Fixed(2)).named("bolstered"),
                    Effect::gain_keyword(Objects::named("bolstered"), Keyword::Trample),
                    Effect::Delayed {
                        at: DelayedAt::NextTime(Box::new(Trigger::deals_damage(
                            ObjectFilter::creature().among(Objects::named("bolstered")),
                            Some(true),
                            DamageRecipient::Player(Who::Any),
                        ))),
                        effect: Box::new(Effect::Convert(Objects::This)),
                        targets: vec![],
                        this_turn: true,
                    },
                ]),
            )
            .with_text("Whenever you attack, bolster 2. The chosen creature gains trample until end of turn. When that creature deals combat damage to a player this turn, convert Optimus Prime."),
        ),
    )
}
