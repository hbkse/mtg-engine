use crate::helpers::*;
use crate::ids::NEZUMI_GRAVEROBBER_NIGHTEYES_THE_DESECRATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nezumi Graverobber: {1}{B}: Exile target card from an opponent's graveyard. If no cards are in that graveyard, flip this creature.
// // Nighteyes the Desecrator: {4}{B}: Put target creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEZUMI_GRAVEROBBER_NIGHTEYES_THE_DESECRATOR, "Nezumi Graverobber", "{1}{B}", &["Rat", "Rogue"], 2, 1)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent))],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // "That graveyard" is an opponent's: the card's owner's.
                Effect::when(
                    Condition::Not(Box::new(Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent)),
                        n: 1,
                    })),
                    Effect::Flip(Objects::This),
                ),
            ]),
        )
        .with_text("{1}{B}: Exile target card from an opponent's graveyard. If no cards are in that graveyard, flip this creature."),
    )
    .flips_into(
        CardDefinition::creature(NEZUMI_GRAVEROBBER_NIGHTEYES_THE_DESECRATOR, "Nighteyes the Desecrator", "", &["Rat", "Wizard"], 4, 2)
            .legendary()
            .with_ability(
                Ability::activated(
                    vec![mana("{4}{B}")],
                    vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))],
                    Effect::put_onto_battlefield(Objects::Target(0)),
                )
                .with_text("{4}{B}: Put target creature card from a graveyard onto the battlefield under your control."),
            ),
    )
}
