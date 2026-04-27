use anchor_lang::prelude::*;

// Reemplaza este ID con el que te asigne Solana Playground después del Build
declare_id!("9GuQ77WYx4KzCRNyK7GDo8EgUz8PiTE5vw2iiTNvevXQ");

#[program]
pub mod gestion_escuela {
    use super::*;

    // 1. CREAR LA ESCUELA
    pub fn crear_escuela(ctx: Context<NuevaEscuela>, nombre_escuela: String) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
        escuela.owner = ctx.accounts.owner.key();
        escuela.nombre = nombre_escuela;
        escuela.alumnos = Vec::new();
        msg!("Escuela creada exitosamente");
        Ok(())
    }

    // 2. AGREGAR ALUMNO
    pub fn agregar_alumno(
        ctx: Context<GestionAlumno>,
        nombre: String,
        grado: String,
        edad: u16,
    ) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
        require!(
            escuela.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let alumno = Alumno {
            nombre,
            grado,
            edad,
        };
        escuela.alumnos.push(alumno);
        msg!("Alumno agregado correctamente");
        Ok(())
    }

    // 3. EDITAR ALUMNO
    pub fn editar_alumno(
        ctx: Context<GestionAlumno>,
        nombre: String,
        nuevo_grado: String,
        nueva_edad: u16,
    ) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
        require!(
            escuela.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let alumnos = &mut escuela.alumnos;
        if let Some(alumno) = alumnos.iter_mut().find(|a| a.nombre == nombre) {
            alumno.grado = nuevo_grado;
            alumno.edad = nueva_edad;
            msg!("Datos del alumno actualizados");
            return Ok(());
        }
        Err(Errores::AlumnoNoExiste.into())
    }

    // 4. ELIMINAR ALUMNO
    pub fn eliminar_alumno(ctx: Context<GestionAlumno>, nombre: String) -> Result<()> {
        let escuela = &mut ctx.accounts.escuela;
        require!(
            escuela.owner == ctx.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let len_antes = escuela.alumnos.len();
        escuela.alumnos.retain(|a| a.nombre != nombre);

        if escuela.alumnos.len() < len_antes {
            msg!("Alumno eliminado");
            Ok(())
        } else {
            Err(Errores::AlumnoNoExiste.into())
        }
    }
}

#[account]
#[derive(InitSpace)]
pub struct Escuela {
    pub owner: Pubkey,
    #[max_len(60)]
    pub nombre: String,
    #[max_len(10)]
    pub alumnos: Vec<Alumno>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Alumno {
    #[max_len(60)]
    pub nombre: String,
    #[max_len(60)]
    pub grado: String,
    pub edad: u16,
}

#[derive(Accounts)]
pub struct NuevaEscuela<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + Escuela::INIT_SPACE,
        seeds = [b"escuela", owner.key().as_ref()],
        bump
    )]
    pub escuela: Account<'info, Escuela>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GestionAlumno<'info> {
    pub owner: Signer<'info>,
    #[account(mut)]
    pub escuela: Account<'info, Escuela>,
}

#[error_code]
pub enum Errores {
    #[msg("No tienes permiso para modificar esta escuela")]
    NoEresElOwner,
    #[msg("El alumno no existe")]
    AlumnoNoExiste,
}
