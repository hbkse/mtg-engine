use crate::helpers::*;
use crate::ids::TAMIYO_COMPLEATED_SAGE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tamiyo, Compleated Sage: Compleated ({G/U/P} can be paid with {G}, {U}, or 2 life. If life was paid, this planeswalker enters with two fewer loyalty counters.)
// +1: Tap up to one target artifact or creature. It doesn't untap during its controller's next untap step.
// −X: Exile target nonland permanent card with mana value X from your graveyard. Create a token that's a copy of that card.
// −7: Create Tamiyo's Notebook, a legendary colorless Book artifact token with "Spells you cast cost {2} less to cast" and "{T}: Draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TAMIYO_COMPLEATED_SAGE,
        "Tamiyo, Compleated Sage",
        "{2}{G}{G/U/P}{U}",
        "Tamiyo",
        5,
    )
    .legendary()
    .with_ability(Ability::compleated())
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(artifact_or_creature()).optional()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
            ]),
        )
        .with_text("+1: Tap up to one target artifact or creature. It doesn't untap during its controller's next untap step."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .any_type(&CardType::PERMANENT_TYPES)
                    .not_type(CardType::Land)
                    .you_control()
                    .mana_value_amount(Amount::X),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // The card as it last existed (400.7j): copy what was moved.
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::named("exiled"),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
},
            ]),
        )
        .with_text("−X: Exile target nonland permanent card with mana value X from your graveyard. Create a token that's a copy of that card."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::create_tokens(token("neo", token_ids::TAMIYOS_NOTEBOOK), 1),
        )
        .with_text("−7: Create Tamiyo's Notebook, a legendary colorless Book artifact token with \"Spells you cast cost {2} less to cast\" and \"{T}: Draw a card.\""),
    )
}
