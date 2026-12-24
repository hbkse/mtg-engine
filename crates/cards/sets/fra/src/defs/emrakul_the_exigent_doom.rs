use crate::helpers::*;
use crate::ids::EMRAKUL_THE_EXIGENT_DOOM;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects, PlayTerms, PlayUntil, ResolutionCost};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emrakul, the Exigent Doom: When you cast this spell, untap all lands you control. Flying, trample. Ward—Sacrifice three permanents. {3}, Exile this card from your hand: Target land gains "{T}: Add {C}{C}" until this card is cast from exile. You may cast this card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMRAKUL_THE_EXIGENT_DOOM,
        "Emrakul, the Exigent Doom",
        "{10}",
        &["Eldrazi"],
        12,
        12,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent().with_type(Land).you_control(),
            )),
        )
        .with_text("When you cast this spell, untap all lands you control."),
    )
    .with_keywords(&[Flying, Trample])
    .with_ability(Ability::ward_with(
        ResolutionCost::SacrificeSeveral {
            filter: ObjectFilter::permanent(),
            count: 3,
        },
        "Sacrifice three permanents.",
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::ExileThisFromHand],
            vec![TargetSpec::object(ObjectFilter::permanent().with_type(Land))],
            Effect::seq(vec![
                // "This card" is the card the cost exiled (rule 400.7).
                Effect::UntilCast {
                    card: Objects::PaidForCost,
                    effect: Box::new(Effect::gain_ability(
                        Objects::Target(0),
                        tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
                            Colorless, Colorless,
                        ]))),
                    )),
                },
                Effect::MayPlay {
                    what: Objects::PaidForCost,
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("{3}, Exile this card from your hand: Target land gains \"{T}: Add {C}{C}\" until this card is cast from exile. You may cast this card for as long as it remains exiled."),
    )
}
