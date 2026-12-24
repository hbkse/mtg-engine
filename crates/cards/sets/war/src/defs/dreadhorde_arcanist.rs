use crate::helpers::*;
use crate::ids::DREADHORDE_ARCANIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dreadhorde Arcanist: Trample
// Whenever this creature attacks, you may cast target instant or sorcery card with mana value less than or equal to this creature's power from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREADHORDE_ARCANIST, "Dreadhorde Arcanist", "{1}{R}", &["Zombie", "Wizard"], 1, 3)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    instant_or_sorcery_in_your_graveyard().max_mana_value_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                )],
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: true,
                    cost: None,
                },
            )
            .with_text("Whenever this creature attacks, you may cast target instant or sorcery card with mana value less than or equal to this creature's power from your graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it instead."),
        )
}
